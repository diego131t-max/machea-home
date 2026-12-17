# Architecture

> **Draft.** The interface below is a proposal to agree on in week 1, so the dashboard can be built
> in parallel with the contracts. Names and types may change; update this file in the same PR.

## Components

| Component | Responsibility |
|-----------|----------------|
| `contracts/assembly` | Units and shares, proposals, votes, quorum and majorities (rules R-01 to R-09). |
| `contracts/budget` | Budget by category, contingency fund, two-approval milestone payments (R-20 to R-24). Asks `assembly` whether a proposal passed. |
| `dashboard/` | Read-only public view. Reads contract getters and events. |
| Off-chain storage | Names, ID numbers, contact data, invoices and minutes. **Never on-chain.** |

## What goes on-chain

Only what is needed to verify: unit numbers, shares, vote choices, amounts, categories, and
SHA-256 hashes of documents (minutes, invoices, contracts with suppliers). Anyone on the internet
can read the chain, so nothing on it may identify a resident. A unit's wallet is linked to the
person off-chain.

Amounts are Colombian pesos as `i128`, simulated: no real money in the prototype.

## Open decision: how a resident votes without a wallet

Residents must not need a wallet, crypto or fees. Two options, to decide in week 1:

- **A. Passkey accounts.** Each owner gets a contract account signed with a passkey (phone
  fingerprint or face). Machea pays the fees. The vote is signed by the owner, so the contract
  verifies who voted. More work.
- **B. Registrar.** An authorized registrar (secretary or administrator) records the votes, also
  the in-person ones. The contract checks the rules and keeps the record, but trusts the registrar
  on who voted what.

Whatever the choice, in-person votes go through a registrar (R-07), and each vote records how it
was cast.

## Proposed interface

### assembly

| Function | Who can call | Purpose |
|----------|--------------|---------|
| `__constructor(admin)` | deploy | Sets the admin. **Exists.** |
| `admin() -> Address` | anyone | **Exists.** |
| `add_unit(unit: u32, share_ppm: u32)` | admin | Registers a unit and its share. |
| `seal_units()` | admin | Freezes units; fails unless shares add up to 1,000,000 (R-02). |
| `open_proposal(kind, call, closes_at, doc_hash) -> u32` | admin | `kind`: Ordinary or Qualified; `call`: First or Second. |
| `cast_vote(proposal, unit, choice, channel)` | unit's voter or registrar | `choice`: Yes, No, Abstain; `channel`: Digital or InPerson. |
| `close(proposal) -> Outcome` | anyone, after `closes_at` | Applies quorum and majority. |
| `outcome(proposal) -> Outcome` | anyone | Read by `budget` and the dashboard. |

### budget

| Function | Who can call | Purpose |
|----------|--------------|---------|
| `__constructor(admin, assembly)` | deploy | **Exists.** |
| `admin()`, `assembly()` | anyone | **Exist.** |
| `set_category(category: Symbol, cap: i128)` | admin | Approved budget by category. |
| `set_approvers(approvers: Vec<Address>, threshold: i128)` | admin | Who approves payments above `threshold` (R-23). |
| `request_spend(category, amount, supplier_hash, proposal: Option<u32>, milestones: Vec<i128>) -> u32` | admin | Fails above the cap unless `proposal` passed (R-20). |
| `approve(spend, approver)` | approver | Second signature. |
| `release_milestone(spend, index)` | admin | Only in order, only when approved (R-24). |
| `category(category) -> (cap, spent)` | anyone | For the dashboard. |

### Events (for the dashboard)

`unit_added`, `units_sealed`, `proposal_opened`, `vote_cast`, `proposal_closed`,
`category_set`, `spend_requested`, `spend_approved`, `milestone_released`.
Each event carries the IDs and amounts above, never personal data.
