use futures_util::StreamExt;
use std::sync::Arc;
use tokio::sync::mpsc;
use tokio::sync::mpsc::error::TrySendError;
use uuid::Uuid;

use super::WebSocketManager;
use crate::websocket::connection::{MessageKind, WsMessage};
use crate::websocket::routing::{parse_channel, shard_for_id, Channel};
use jambo_core::observability::metrics;
use jambo_domain::game::service::compute_display_position;
use jambo_domain::messaging::events::{GameEvent, GameStartedPlayer, RoomEvent, UserEvent};
use jambo_domain::messaging::RedisClient;

/// Capacity of the per-shard fan-out queue between the single Redis subscriber
/// and the shard workers. Bounded so a stalled shard cannot grow memory without
/// bound; overflow is dropped and counted (snapshots self-heal the gap).
const FANOUT_QUEUE_CAPACITY: usize = 1024;

/// Channel patterns the single subscriber listens to. Each published event is
/// delivered once to this subscriber and then fanned out to exactly one shard.
const SUBSCRIBE_PATTERNS: [&str; 3] = ["game:*", "room:*", "user:*"];

/// Upper bound on the exponential reconnect backoff between subscribe attempts.
const SUBSCRIBE_RETRY_CAP_SECS: u64 = 30;

/// A raw Redis message routed to a single shard worker for deserialization and
/// delivery. The payload is moved (not cloned) so each event is allocated once.
struct FanoutMessage {
    channel: Channel,
    payload: String,
}

impl WebSocketManager {
    /// Start the Redis subscription pipeline: a single `psubscribe` task that
    /// receives every published event, plus `shard_count` worker tasks that
    /// deserialize and deliver the events in parallel. This should be called
    /// once when the server starts.
    pub async fn start_redis_subscriber(&self) -> anyhow::Result<()> {
        tracing::info!("Starting Redis subscriber");
        let redis_client = match self.redis_client().await {
            Some(client) => client,
            None => {
                tracing::warn!("No Redis client available, skipping Redis subscription");
                return Ok(());
            }
        };

        let shard_count = self.shard_count;
        tracing::info!(
            "[WS-INFO] Redis subscriber shard_count={} (patterns: {})",
            shard_count,
            SUBSCRIBE_PATTERNS.join(", ")
        );

        let workers = self.spawn_fanout_workers(shard_count);
        self.spawn_subscriber(redis_client, workers, shard_count);

        Ok(())
    }

    /// Spawn one worker task per shard, each draining its own fan-out queue and
    /// delivering deserialized events to the matching connection map.
    fn spawn_fanout_workers(&self, shard_count: usize) -> Vec<mpsc::Sender<FanoutMessage>> {
        (0..shard_count)
            .map(|_| {
                let (sender, receiver) = mpsc::channel(FANOUT_QUEUE_CAPACITY);
                let manager = self.clone();
                tokio::spawn(fanout_worker_loop(manager, receiver));
                sender
            })
            .collect()
    }

    /// Spawn the single subscriber task that receives every published event and
    /// fans each one out to the shard worker that owns its entity id.
    fn spawn_subscriber(
        &self,
        mut redis: RedisClient,
        workers: Vec<mpsc::Sender<FanoutMessage>>,
        shard_count: usize,
    ) {
        tokio::spawn(async move {
            let mut attempt: u64 = 0;

            loop {
                let mut pubsub = match redis.psubscribe(&SUBSCRIBE_PATTERNS).await {
                    Ok(ps) => {
                        attempt = 0;
                        metrics::REDIS_SUBSCRIBER_SHARDS_ACTIVE.set(shard_count as f64);
                        tracing::info!("Redis subscriber connected ({} shards)", shard_count);
                        ps
                    }
                    Err(e) => {
                        attempt += 1;
                        let delay = backoff_secs(attempt);
                        tracing::error!(
                            "Redis subscribe attempt {} failed: {}, retrying in {}s",
                            attempt,
                            e,
                            delay
                        );
                        tokio::time::sleep(std::time::Duration::from_secs(delay)).await;
                        continue;
                    }
                };

                let mut stream = pubsub.on_message();
                while let Some(msg) = stream.next().await {
                    let channel: String = msg.get_channel().unwrap_or_default();
                    let payload: String = msg.get_payload().unwrap_or_default();
                    dispatch_to_worker(&workers, shard_count, channel, payload);
                }

                metrics::REDIS_SUBSCRIBER_SHARDS_ACTIVE.set(0.0);
                tracing::warn!("Redis subscriber disconnected, reconnecting...");
                tokio::time::sleep(std::time::Duration::from_secs(1)).await;
            }
        });
    }

    /// Route a parsed game event to the appropriate delivery method.
    pub(super) async fn route_event(&self, game_id: Uuid, event: GameEvent) {
        // Log the concrete event variant so we can detect duplicate
        // deliveries of the same event (the logs showed the same game event
        // processed twice within ~0.3ms).
        tracing::debug!(
            "[WS-DIAG] route_event: game {} -> variant={}",
            game_id,
            event.variant_name()
        );
        match &event {
            GameEvent::CardsDealt { player_id, .. } => {
                self.send_to_player(game_id, *player_id, &event.to_json(), MessageKind::Control)
                    .await;
            }
            GameEvent::ClaimOffered { player_id, .. } => {
                self.send_to_player(game_id, *player_id, &event.to_json(), MessageKind::Control)
                    .await;
            }
            GameEvent::GameStarted { .. } => {
                self.send_game_started_per_player(game_id, &event).await;
            }
            GameEvent::PlayerKicked { player_id, .. } => {
                self.broadcast_to_game(game_id, &event.to_json(), MessageKind::Control)
                    .await;
                self.remove_player_connections(game_id, *player_id).await;
                if let Some(db) = self.db.clone() {
                    crate::websocket::game_state::send_snapshots_to_all_players(self, &db, game_id)
                        .await;
                }
            }
            _ => {
                self.broadcast_to_game(game_id, &event.to_json(), MessageKind::Control)
                    .await;
            }
        }
    }

    /// Send a message to connections of a game that have not yet registered a
    /// player identity. Used as a fallback so lobby members who joined before
    /// their player id arrived still receive game-scoped broadcasts.
    pub async fn send_to_unidentified(&self, game_id: Uuid, message: &str, kind: MessageKind) {
        let targets = {
            let shard = self.shard(game_id).read().await;
            shard
                .connections
                .get(&game_id)
                .map(|conns| {
                    conns
                        .iter()
                        .filter(|c| c.player_id.is_none())
                        .map(|c| (c.id, c.sender.clone()))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        };
        if targets.is_empty() {
            return;
        }

        let msg = WsMessage {
            payload: Arc::from(message),
            kind,
        };
        let slow = Self::deliver(&msg, &targets);
        self.disconnect_slow_consumers(game_id, slow).await;
    }

    /// Send a personalized GameStarted event to each player with `display_position`
    /// rotated so that the receiving player is always at position 0 (south).
    /// Spectators receive the original (non-rotated) event.
    pub(super) async fn send_game_started_per_player(&self, game_id: Uuid, event: &GameEvent) {
        let (players, current_turn, game_mode, correlation_id) = match event {
            GameEvent::GameStarted {
                players,
                current_turn,
                game_mode,
                correlation_id,
                ..
            } => (players, current_turn, game_mode, correlation_id),
            _ => return,
        };

        let num_players = players.len();

        for player in players {
            let my_position = player.position as usize;

            let rotated_players: Vec<GameStartedPlayer> = players
                .iter()
                .map(|p| {
                    let display_pos =
                        compute_display_position(p.position as usize, num_players, my_position);
                    GameStartedPlayer {
                        id: p.id,
                        name: p.name.clone(),
                        position: p.position,
                        display_position: display_pos as i32,
                        cards_count: p.cards_count,
                        player_type: p.player_type.clone(),
                    }
                })
                .collect();

            let personalized = GameEvent::GameStarted {
                game_id,
                players: rotated_players,
                current_turn: *current_turn,
                game_mode: game_mode.clone(),
                correlation_id: *correlation_id,
            };

            self.send_to_player(
                game_id,
                player.id,
                &personalized.to_json(),
                MessageKind::Control,
            )
            .await;
        }

        // Fallback: connections that have not yet registered their player
        // identity (e.g. a lobby member whose join_game identity arrived late)
        // still need to learn the game started so they can leave the lobby. They
        // receive the non-rotated event; the personalized game_state_snapshot
        // corrects seat positions once they re-join with identity.
        self.send_to_unidentified(game_id, &event.to_json(), MessageKind::Control)
            .await;

        // Spectators get the public (non-rotated) game_started.
        self.send_to_spectators(game_id, &event.to_json(), MessageKind::Control)
            .await;
    }

    /// Route a parsed room event to broadcast to room connections.
    pub(super) async fn route_room_event(&self, room_id: Uuid, event: RoomEvent) {
        // When a new game starts in a run, re-point any run spectators so they
        // follow the run across games (a run spectate token is run-scoped, not
        // game-scoped).
        if let RoomEvent::GameStarted {
            run_id, game_id, ..
        } = &event
        {
            self.re_point_run_spectators(*run_id, *game_id).await;
        }
        self.broadcast_to_room(room_id, &event.to_json(), MessageKind::Control)
            .await;
    }

    /// Route a parsed user event to the target user's connections.
    pub(super) async fn route_user_event(&self, user_id: Uuid, event: UserEvent) {
        self.broadcast_to_user(user_id, &event.to_json(), MessageKind::Control)
            .await;
    }
}

/// Capped exponential backoff (1s, 2s, 4s, ... up to 30s) for a failed
/// subscribe attempt.
fn backoff_secs(attempt: u64) -> u64 {
    (1u64 << attempt.min(5)).min(SUBSCRIBE_RETRY_CAP_SECS)
}

/// Parse the channel name, hash the entity id to its owning shard, and hand the
/// raw payload to that shard's worker. Unparseable channels and full worker
/// queues are logged and dropped.
fn dispatch_to_worker(
    workers: &[mpsc::Sender<FanoutMessage>],
    shard_count: usize,
    channel: String,
    payload: String,
) {
    let Some(channel) = parse_channel(&channel) else {
        tracing::warn!("Received message on unexpected channel: {}", channel);
        return;
    };

    let target = shard_for_id(channel.id(), shard_count);
    match workers[target].try_send(FanoutMessage { channel, payload }) {
        Ok(()) => {}
        Err(TrySendError::Full(_)) => {
            metrics::WS_REDIS_FANOUT_DROPPED_TOTAL.inc();
        }
        Err(TrySendError::Closed(_)) => {
            tracing::error!("Fan-out worker {} is closed; dropping event", target);
        }
    }
}

/// Drain a shard's fan-out queue, deserializing and delivering each message.
async fn fanout_worker_loop(
    manager: WebSocketManager,
    mut receiver: mpsc::Receiver<FanoutMessage>,
) {
    while let Some(message) = receiver.recv().await {
        deliver_message(&manager, message).await;
    }
}

/// Deserialize and deliver a message on its owning shard.
async fn deliver_message(manager: &WebSocketManager, message: FanoutMessage) {
    match message.channel {
        Channel::Game(game_id) => deliver_game_message(manager, game_id, &message.payload).await,
        Channel::Room(room_id) => deliver_room_message(manager, room_id, &message.payload).await,
        Channel::User(user_id) => deliver_user_message(manager, user_id, &message.payload).await,
    }
}

/// Deserialize a game event and route it; on a parse failure, surface an error
/// to the game's connections instead of silently dropping the message.
async fn deliver_game_message(manager: &WebSocketManager, game_id: Uuid, payload: &str) {
    match serde_json::from_str::<GameEvent>(payload) {
        Ok(event) => manager.route_event(game_id, event).await,
        Err(e) => {
            tracing::error!("Failed to parse game event for game {}: {}", game_id, e);
            manager
                .send_error(game_id, "Failed to process game event", "ws:parse_error")
                .await;
        }
    }
}

/// Deserialize a room event and broadcast it; on a parse failure, relay the raw
/// payload so room members still receive it.
async fn deliver_room_message(manager: &WebSocketManager, room_id: Uuid, payload: &str) {
    match serde_json::from_str::<RoomEvent>(payload) {
        Ok(event) => manager.route_room_event(room_id, event).await,
        Err(e) => {
            tracing::warn!("Failed to parse room event for room {}: {}", room_id, e);
            manager
                .broadcast_to_room(room_id, payload, MessageKind::Control)
                .await;
        }
    }
}

/// Deserialize a user event and broadcast it; on a parse failure, relay the raw
/// payload so the user still receives it.
async fn deliver_user_message(manager: &WebSocketManager, user_id: Uuid, payload: &str) {
    match serde_json::from_str::<UserEvent>(payload) {
        Ok(event) => manager.route_user_event(user_id, event).await,
        Err(e) => {
            tracing::warn!("Failed to parse user event for user {}: {}", user_id, e);
            manager
                .broadcast_to_user(user_id, payload, MessageKind::Control)
                .await;
        }
    }
}
