# Public dashboard

Read-only view of one synthetic complex on Stellar testnet. Owner: dashboard lead.
Framework not chosen yet.

It should show, in plain language:

- Approved budget against spending, by category.
- Every proposal, its result, the quorum reached and the majority it needed.
- Payments to suppliers, by milestone, with who approved them.
- A link from each record to the transaction on a Stellar explorer.

It reads the contracts' events and getters described in [`docs/architecture.md`](../docs/architecture.md).
Until the contracts are deployed, build against the sample data shapes listed there.

Residents never need a wallet, crypto or fees to read the dashboard.
