use soroban_sdk::contracterror;

/// Stable application errors (BLUEPRINT §9). Never renumber.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    /// Unsupported pair: equal, self-referencing or non-seven-decimal tokens.
    BadPair = 1,
    /// Conflicting or forbidden participants.
    BadParty = 2,
    /// Zero nonce.
    BadKey = 3,
    AlreadyExists = 4,
    NotFound = 5,
    WrongPhase = 6,
    /// Invalid deadline at opening or a signed deadline that does not match.
    BadDeadline = 7,
    /// Live action at or after the deadline.
    DeadlinePassed = 8,
    /// Expiry before the deadline.
    TooEarly = 9,
    BadSlot = 10,
    BadQty = 11,
    BadPrice = 12,
    SlotFunded = 13,
    /// Missing bids or partial deposits.
    Incomplete = 14,
    /// Failed eligibility where every participant is required.
    Ineligible = 15,
    /// Quantity exceeds the computed one-exclusion capacity.
    UnsafeSize = 16,
    /// Invalid live survivor set or no full fill at the sealed floor.
    NoCoverage = 17,
    /// Signed mask differs from the live route.
    RouteChanged = 18,
    BadMinimum = 19,
    /// Missing or zero claim.
    NoRefund = 20,
    ShortInventory = 21,
    Arithmetic = 22,
    /// Quote balance does not cover aggregate liabilities.
    Insolvent = 23,
    /// Observed quote movement differs from the expected amount.
    BadDelta = 24,
}
