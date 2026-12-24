# UI checks of 21 December 2026

> Written for the earlier interface with a simulator and an order desk. The site was reduced to the liquidation on 24 December 2026.

This list describes the interface before the live sale and asset check were added.

## Stellar Testnet app · 21 December 2026

- `npm test` passed 14 tests. Coverage includes integer input, order keys, role and expiry controls, transaction encoding, account and network checks, signature validation, mismatched hashes and pending versus confirmed transactions.
- `npm run verify:testnet` read the real settlement receipt and reserves and simulated an unsigned order. A busy preflight queue was observed. Only simulations retry that rejection, after 500 and 1,000 ms. Signed submissions are never automatically repeated.
- The desktop and mobile browser walkthrough covered the demo receipt, lookup, invalid addresses and absent extension. A sweep of 25 viewport widths across the three order modes found no horizontal page overflow. The final mobile receipt showed the two 400-unit fills and 776 tUSD.
- In a local test, blocking the contract endpoint while leaving Horizon online produced four verified historical hashes. This exercises fallback handling. Archival itself was not triggered.
- No browser extension was available. A local test signer exercised the wallet interface without broadcasting. In a separate local browser build with a mock wallet and submission disabled, a live unsigned simulation opened the order review with the fee shown. The mock wallet declined and the UI closed the review without a transaction link. Approval, rejection and submission using a real extension remain unverified.

## Offline simulator · 16 December 2026

The following checks cover the original simulator for the treasury example. A passing check is specific to the cases below.

## Interaction, evidence and accessibility

| Check | Result | Observation |
| --- | --- | --- |
| R-02 | PASS | Visible UI text uses sentences and middle dots for short metadata. |
| R-03 | PASS | Checked 26 frame widths from 320 through 1920 px. No page overflow, card clipping at the edges or header overlap in the width scan. |
| R-17 | PASS | Bid sizes, rates, floor and deposits match the treasury example. |
| R-18 | PASS | No endorsements or user counts. |
| R-23 | PASS | Outro uses a prototype monogram and geometric A/B/C symbols. No identity claims or portraits. |
| R-24 | PASS | Overview, simulator, walkthrough and evidence anchors resolve. The two GitHub destinations responded. The testnet explorer displayed the contract and four successful transactions. |
| R-25 | PASS | Sample contrast checks included 6.87:1 for secondary text on a card, 5.78:1 for white on the brightest action hover and 9.28:1 for the size shortcut. |
| R-26 | PASS | Exercised quantity, range, reset, maximum, review, four buyer sets, simulation, return, close, section links, mobile menu and four walkthrough controls. |
| R-27 | PASS | Blank, zero, nonnumeric, decimal and out-of-range quantities clear proceeds and disable review. All calculations are local and synchronous. |
| R-28 | N/A | No FAQ. |
| R-32 | PASS | Keyboard navigation reached the mobile links. ArrowRight changed 800 to 801. Enter opened the dialog. Escape closed it and restored focus. |
| R-33 | PASS | Changes live in HTML, source styles, modules and build settings. |
| R-34 | N/A | Only the dark design is offered. |
| R-35 | PASS | Ran the build, Node tests and browser walkthrough. Opened the simulator at 800. Payouts were 790, 776, 786 and 790 tUSD in the four scenarios. |
| R-36 | PASS | Simulation and testnet evidence are distinguished. The footer identifies an unaudited prototype. |
| R-37 | PASS | See the design reference and rationale in UI-DESIGN.md. |
| R-38 | PASS | Contract ID and transaction hashes match the checked-in testnet record. |
| R-39 | PASS | Native inputs and modal, labels, focus indicators and reduced motion. Tested the mobile menu and route change with reduced motion enabled. |
| R-40 | PASS | Fonts and scripts are embedded. Both canvas areas reserve space. There is no remote asset loader. |

## Visual decisions

| Check | Result | Purpose |
| --- | --- | --- |
| R-01 | PASS | The title gradient and maroon action establish the reading order. |
| R-04 | PASS | Stacked bids, banknote units, protection and issuer symbols distinguish roles. |
| R-06 | PASS | The geometric display face identifies Outro. Small mono captions mark network and walkthrough details. |
| R-07 | PASS | The faint grid ties the opening layout to the measured price diagram and the supplied reference. |
| R-08 | PASS | The horizontal arrow advances to review. Diagonal arrows denote external records. |
| R-09 | PASS | The network name is a plain label with no status claim. |
| R-10 | PASS | Blur is reserved for the editable surface and dialog backdrop. Wings have fixed dark fills. |
| R-12 | PASS | Elevation separates the overlapping order and supporting information. |
| R-13 | PASS | Light traces frame the quote. Status text is steady. |
| R-14 | PASS | Bid list, price curve and input form show different parts of one calculation. |
| R-19 | PASS | Intro highlights finish within 3.3 seconds. Step changes draw a route in 1.25 seconds. No loop. |
| R-22 | PASS | The walkthrough plots the recorded route and refunds. The backdrop is decorative. |

## Composition

| Check | Result | Observation |
| --- | --- | --- |
| Direction | PASS | The design note specifies ENERGY 2, RHYTHM 2 and MOTION 2 for a treasury demo. |
| Rhythm | PASS | The three-surface quote changes to a split walkthrough and a short ledger. |
| Focus | PASS | Each scene centres on the order, selected transfer or ledger record. |
| Space | PASS | The lead, inputs and evidence use distinct spacing scales. |
| Accent | PASS | Maroon indicates the simulation action and selected routes. |
| Motif | PASS | Converging paths repeat in the order backdrop and split-payment drawing. |
| Reference | PASS | The supplied midnight palette and centred composition informed the first pass. |

## Quality

| Check | Result | Observation |
| --- | --- | --- |
| C-1 | PASS | The panels answer quantity, price and liquidity questions. |
| C-2 | PASS | Each local action changes state or moves to a named section. |
| C-3 | PASS | Each section shows the example, explains the change or supplies evidence. |
| C-4 | PASS | Desktop and phone previews plus width and keyboard checks are described above. |
| C-5 | PASS | The example is identified as synthetic. |
| R-05 | PASS | Four states correspond to the actual sale lifecycle. |
| R-11 | PASS | Rounded actions, rectangular fields and larger panel corners distinguish controls. |
| R-15 | PASS | Actions name the next step, including Simulate exit and View contract. |
| R-16 | PASS | Copy describes price, size and receipt. |
| R-20 | PASS | The 801 rejection and B+C settlement distinguish this contract. |
| R-21 | PASS | The dark theme follows the supplied design. |
| R-29 | PASS | Near-black and silver form the base with maroon accents. |
| R-30 | PASS | The reference composition now houses a working order simulator. |
| R-31 | PASS | UI-DESIGN.md records the purpose of the typography, light paths, cards and responsive order. |

The screen checks use browser emulation. Real device, screen-reader and cross-engine coverage have not been established. The simulator does not sign, submit, or read live orders.
