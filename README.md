# Machea Home

Governance and budgeting for Colombian residential complexes (*propiedad horizontal*), on Stellar.

Machea Home is a set of open Soroban smart contracts and a public read-only dashboard. The contracts
enforce the voting and spending rules set by Colombian law (Law 675 of 2001) and give every resident
a public view of where each payment goes.

> **Status: planned, not built yet.** This repository was opened for a 30-day sprint proposed to the
> Stellar Instawards LATAM program (December 2026 cohort). The problem and the approach are
> hypotheses we have not yet validated with users.

## What the sprint will deliver (proposed)

1. **Assembly contract.** Units with ownership shares, quorum (more than half of the shares), simple
   majority, the 70% qualified majority for the decisions that require it, and second-call rules.
2. **Budget contract.** Approved budget by category with spending caps, a contingency fund released
   only with assembly approval, and two-signature payments to suppliers.
3. **Public dashboard.** Budget against spending, every income, expense and vote, shown in plain
   language for one synthetic complex on Stellar testnet.

## Out of scope for the sprint

Mainnet, real money or stablecoins, any token for residents, real resident data, and legal advice.

## Repository layout

| Path | What it holds |
|------|---------------|
| [`contracts/assembly`](contracts/assembly) | Soroban contract for units, shares, votes, quorum and majorities. Skeleton. |
| [`contracts/budget`](contracts/budget) | Soroban contract for budget caps, contingency fund and two-approval payments. Skeleton. |
| [`dashboard/`](dashboard) | Public read-only dashboard. Not started. |
| [`docs/rules.md`](docs/rules.md) | Rules from Law 675 the contracts must enforce, each with an ID. Pending legal review. |
| [`docs/architecture.md`](docs/architecture.md) | Components, what goes on-chain, and the proposed contract interface. |
| [`docs/interviews/`](docs/interviews) | Interview guide, privacy rules and summary template. |

To build, test and deploy, see [CONTRIBUTING.md](CONTRIBUTING.md).

## Part of Machea

Machea is a Colombian real-estate technology company. Website: https://www.machea.co

## License

To be decided before the first code is published.
