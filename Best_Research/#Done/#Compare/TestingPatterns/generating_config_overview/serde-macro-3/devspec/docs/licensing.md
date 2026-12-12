# Licensing decision for `devspec`

**PolyForm Noncommercial 1.0.0 OR PolyForm Small Business 1.0.0, with a separate paid commercial agreement.** This model covers both `devspec` and `devspec_macros`. Users may choose either public license that covers their use.

**Status — pending legal review.** This guide summarizes the decision. The [crate notice](../LICENSE), the applicable license and any separate agreement govern use. Send commercial inquiries to [Timothy Stoltzner Rasmussen](mailto:Timothy.s.rasmussen@gmail.com).

## Why this model

Our priority is to let people experiment and qualifying small companies ship proprietary applications for free, while reserving commercial use outside the public grants for paying customers. A small team inside a large company should assess eligibility across the corporate group.

The trade-off is that `devspec` is **source-available**. The [Open Source Definition, section 6](https://opensource.org/osd) requires freedom to use software in any field of endeavor, including business. Publishing a project's source does not automatically qualify it for free use. A maintainer who needs unrestricted downstream commercial use would need separate permission or a different dependency.

We ruled out an AGPL alternative because a business of any size could choose it and comply without paying. [AGPLv3 section 13](https://opensource.org/license/agpl-3.0) addresses source access for remote users of modified versions. It sets no company-size threshold.

## How to assess a use

| Scenario | Intended route |
| --- | --- |
| A developer builds a personal hobby project with no anticipated commercial application | PolyForm Noncommercial |
| An educational institution uses the library | PolyForm Noncommercial under its listed organization provision |
| A qualifying small company builds a proprietary service | PolyForm Small Business |
| A five-person team at a large retail group uses the library in a proprietary order service | Paid agreement if neither public grant applies |
| A public repository distributes a binary containing `devspec` | Check the distributor's eligibility, notice obligations, and recipients' rights separately |

[PolyForm Noncommercial 1.0.0](https://spdx.org/licenses/PolyForm-Noncommercial-1.0.0.html) covers noncommercial purposes and expressly lists certain organizations. Some large institutions qualify regardless of size. Commercial work performed by an individual still needs a qualifying basis.

[PolyForm Small Business 1.0.0](https://spdx.org/licenses/PolyForm-Small-Business-1.0.0.html) requires both conditions below. Include controlling, controlled, and commonly controlled organizations as defined in the license.

- Fewer than 100 people working as employees and independent contractors combined.
- Prior tax year revenue below the inflation-adjusted equivalent of US$1 million in 2019, using the license's specified CPI-U series.

Recheck eligibility when the group grows, changes ownership, or starts a new tax year. If neither public license covers a proposed use that requires permission, obtain a commercial agreement before proceeding or omit the library.

## What matters for a Rust dependency

A startup can qualify for free use while its enterprise customer falls outside both grants. This matters when the startup ships an executable containing `devspec`. Both PolyForm licenses require passing along terms or their URL and any required notices. Neither lets the startup sublicense its rights to its customers.

Before release, have counsel review three cases separately — a customer receiving a linked binary, a customer accessing a hosted service, and a customer receiving only generated JSON or OpenAPI files. Our product goal is for users to share their own generated specifications freely. The commercial terms should explicitly cover redistribution, affiliates, contractors, and the transition when a customer outgrows the free tier.

## Developer tools, training and text and data mining

Assess each use and each party separately. Both public grants remain intact. The reservation in each crate’s `LICENSE` applies only where the licensor can reserve rights.

| Scenario | How to apply the policy |
| --- | --- |
| A licensed team indexes the code locally, searches documentation or uses AI-assisted review | The notice adds no separate fee for these covered activities. Check the chosen license’s distribution terms before sending copies to a third party. |
| A tool provider retains those copies to train its own model | Assess the provider’s purpose and eligibility independently. The customer cannot sublicense its PolyForm rights. |
| A qualifying small business fine-tunes a model for its own benefit | The Small Business grant may cover the use. Commercial training alone does not trigger a fee. |
| A commercial lab outside both grants trains a model or redistributes a dataset containing the code | If the activity requires permission and no other agreement covers it, obtain a paid license first. Check redistribution rights independently of training rights. |

A blanket ban on commercial training would change the licensing decision. Before adding any such exclusion, have counsel review the new terms and update both manifests and notices to describe them accurately.

### Publishing a machine-readable reservation

[Directive (EU) 2019/790, recital 18 and Articles 3 and 4](https://eur-lex.europa.eu/legal-content/EN/ALL/?uri=CELEX%3A32019L0790) addresses how rights holders can reserve text and data mining rights online. Article 3 separately protects qualifying scientific research. Review national implementation and the delivery method with counsel.

On a host you control, configure the following [TDMRep response header](https://www.w3.org/community/reports/tdmrep/CG-FINAL-tdmrep-20240510/) for project-owned source and documentation where the reservation applies.

```http
TDM-Reservation: 1
```

Check the final HTTP response for representative pages and downloads after redirects and CDN caching. Confirm which third-party hosts support reservations separately. Bundling a notice in a crate does not configure headers on a registry or hosting service.

### Commercial terms and remedies

Keep records of negotiated agreements and comparable transactions. A published rate may help document pricing, but it does not establish infringement or the amount of recoverable damages. For US claims, ask counsel about registration timing before publication and the available remedies under [17 USC § 412](https://www.law.cornell.edu/uscode/text/17/412) and [§ 504](https://www.law.cornell.edu/uscode/text/17/504).

## Release checklist

- Confirm ownership and rights to license both crates, including outside contributions and third-party obligations.
- Have IP counsel review redistribution, commercial agreements and the scope and delivery of the mining reservation.
- Verify that the licensing mailbox works and that both notices identify the correct copyright holder.
- Inspect both packages for `LICENSE`, `LICENSE-NONCOMMERCIAL` and `LICENSE-SMALL-BUSINESS`. Preserve the two public texts unmodified.
- Check that both manifests use the same [Cargo license expression](https://doc.rust-lang.org/cargo/reference/manifest.html#the-license-and-license-file-fields) and that the intended registry accepts it.

```toml
license = "PolyForm-Noncommercial-1.0.0 OR PolyForm-Small-Business-1.0.0"
```
