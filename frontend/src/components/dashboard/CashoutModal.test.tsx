import { describe, it, expect, vi } from 'vitest';
import { render, screen } from '@testing-library/react';
import CashoutModal from './CashoutModal';

const baseProps = {
  open: true,
  config: {
    enabled: true,
    minCredits: 300,
    creditsPerEur: 300,
    maxEurCents: 2000,
  },
  credits: '250',
  destination: '',
  connecting: false,
  submitting: false,
  error: null,
  onClose: vi.fn(),
  onCreditsChange: vi.fn(),
  onMethodChange: vi.fn(),
  onDestinationChange: vi.fn(),
  onConnectBank: vi.fn(),
  onSubmit: vi.fn(),
};

describe('CashoutModal', () => {
  it('shows the connect button for an unverified Stripe account', () => {
    render(
      <CashoutModal {...baseProps} method="stripe_connect" connectAccountStatus={null} />,
    );

    expect(screen.getByRole('button', { name: 'Connect bank account' })).toBeInTheDocument();
    expect(
      screen.queryByText('Your bank account is verified. You can request a payout.'),
    ).not.toBeInTheDocument();
  });

  it('hides the connect button and shows a confirmation for a verified Stripe account', () => {
    render(
      <CashoutModal {...baseProps} method="stripe_connect" connectAccountStatus="verified" />,
    );

    expect(screen.getByText('Your bank account is verified. You can request a payout.')).toBeInTheDocument();
    expect(screen.queryByRole('button', { name: 'Connect bank account' })).not.toBeInTheDocument();
  });

  it('shows the PayPal email input when the PayPal method is selected', () => {
    render(
      <CashoutModal {...baseProps} method="paypal_email" connectAccountStatus="verified" />,
    );

    expect(screen.getByLabelText('PayPal email')).toBeInTheDocument();
    expect(screen.queryByRole('button', { name: 'Connect bank account' })).not.toBeInTheDocument();
  });
});
