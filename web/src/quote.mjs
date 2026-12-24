// Only the treasury_example book is supported. Bids are already sorted by price.
export const bids = [
  {slot: 'A', cap: 600, price: 9900000n},
  {slot: 'B', cap: 400, price: 9800000n},
  {slot: 'C', cap: 600, price: 9600000n},
];
export const floorPrice = 9700000n;
export const holding = 1000;
export const exclusions = [6, 5, 3];

export function money(atoms) {
  const digits = atoms.toString().padStart(8, '0');
  const whole = BigInt(digits.slice(0, -7)).toLocaleString('en-US');
  const fraction = digits.slice(-7).replace(/0+$/, '').padEnd(2, '0');
  return `${whole}.${fraction}`;
}

// Two decimals are enough to read. The ledger keeps all seven.
export const short = atoms => money(BigInt(atoms) - BigInt(atoms) % 100000n);

export function route(qty, mask) {
  if (!Number.isInteger(qty) || qty < 1 || qty > holding) throw new RangeError('Invalid size');
  if (mask !== 7 && !exclusions.includes(mask)) throw new RangeError('Unsupported buyer set');
  const units = [], refunds = [];
  let left = qty, total = 0n;
  for (const [i, bid] of bids.entries()) {
    const amount = (mask & (1 << i)) ? Math.min(left, bid.cap) : 0;
    units.push(amount);
    total += BigInt(amount) * bid.price;
    refunds.push(BigInt(bid.cap - amount) * bid.price);
    left -= amount;
  }
  if (left) throw new RangeError('Insufficient bids');
  return {units, total, refunds};
}

export function quote(qty) {
  const worst = exclusions.map(m => route(qty, m).total).reduce((a,b) => a < b ? a : b);
  const floor = BigInt(qty) * floorPrice;
  return {worst, floor, safe: worst >= floor};
}

function findLimit() {
  let low = 0, high = holding;
  while (low < high) {
    const mid = Math.ceil((low + high) / 2);
    if (quote(mid).safe) low = mid;
    else high = mid - 1;
  }
  return low;
}
export const maxQuantity = findLimit();
