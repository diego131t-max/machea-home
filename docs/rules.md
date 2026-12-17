# Rules the contracts must enforce

> **Pending legal review.** This is the team's reading of Law 675 of 2001 (*Régimen de Propiedad
> Horizontal*). Every rule marked **To confirm** must be checked by a lawyer specialized in
> *propiedad horizontal* before it is coded as final. A wrong reading of a quorum or a majority
> becomes a bug in the contract.

Each rule has an ID. Tests that check a rule carry its ID in their name, for example
`r04_ordinary_majority_needs_more_than_half_of_present_shares`.

## Assembly

| ID | Rule | Source | Status |
|----|------|--------|--------|
| R-01 | Each unit votes with its ownership share (*coeficiente de copropiedad*), not one unit one vote. | Law 675, art. 37 | To confirm |
| R-02 | Shares of all units add up to exactly 100%. Stored as parts per million (1,000,000 = 100%) so shares with several decimals fit. | Complex's *reglamento* | To confirm: what to do when the *reglamento*'s shares do not add up exactly because of rounding |
| R-03 | First call: the assembly can deliberate only with units holding more than half of all shares. | Law 675, art. 45 | To confirm |
| R-04 | Ordinary decisions pass with the favourable vote of "half plus one" of the shares present. In code this needs an exact rule: strictly more than 50% of present shares, or something else. | Law 675, art. 45 | **To confirm: exact formula** |
| R-05 | Some decisions need 70% of **all** shares of the complex, not of those present (e.g. extraordinary fees above four times the monthly ordinary fee, changes to the *reglamento*). | Law 675, art. 46 | **To confirm: full list of decisions** |
| R-06 | Second call: if there is no quorum, a new meeting on the third business day after, which decides with any plural number of owners whatever their shares. Whether R-05 still applies at a second call. | Law 675, art. 41 | **To confirm** |
| R-07 | Owners who do not take part digitally can still vote in person. Their votes are recorded by a registrar and marked as in-person. | Team decision; no owner can be excluded | Agreed |
| R-08 | Votes by proxy (*poderes*): who can hold them and how many. | Law 675 / *reglamento* | **To confirm** |
| R-09 | Whether an owner in arrears can vote. | Law 675 / case law | **To confirm** |

## Budget

| ID | Rule | Source | Status |
|----|------|--------|--------|
| R-20 | Approved budget by category; a spend that exceeds its category's cap is rejected unless an assembly decision covers it. | Team design | Agreed |
| R-21 | Contingency fund (*fondo de imprevistos*): funded with a surcharge of at least 1% of the annual budget for common expenses. Check whether the 1% is a yearly contribution or a minimum balance. | Law 675, art. 35 | **To confirm** |
| R-22 | Contingency fund can only be spent with the approval the law or the *reglamento* requires. | Law 675, art. 35 | To confirm |
| R-23 | Payments above a configurable amount need two approvals (for example the administrator and the council president). Internal control chosen by the complex, **not** required by Law 675, so it is configurable. | Team design | Agreed |
| R-24 | Supplier payments are released by milestone, each one only after the previous one. | Team design | Agreed |

## What the contracts do not do

- They do not replace the administrator, the council or the assembly, nor their legal duties.
- They do not move real money in the prototype: payments are recorded authorizations on testnet.
- Even with real money later, funds held in a bank are outside the contract. The contract records
  what was authorized; it cannot stop a bank transfer.
- They cannot know whether the data entered is true. Supporting documents and audits are still needed.

## Questions for the lawyer

1. R-04: exact formula for the ordinary majority with shares.
2. R-05: complete list of decisions that need 70%, and any that need unanimity.
3. R-06: does a second call lower the 70% decisions too?
4. R-08 and R-09: proxies and owners in arrears.
5. R-21: the 1% of the contingency fund, yearly or minimum balance.
6. Does a vote recorded with a digital signature need anything else to be valid in the minutes (*acta*)?
