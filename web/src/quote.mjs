// The book of the examples, what an order can still sell, and how amounts are written.
export const slots = ['a', 'b', 'c'];
export const bids = [
  {slot: 'A', cap: 600, price: 9900000n},
  {slot: 'B', cap: 400, price: 9800000n},
  {slot: 'C', cap: 600, price: 9600000n},
];
export const floorPrice = 9700000n;

export function money(atoms) {
  const digits = atoms.toString().padStart(8, '0');
  const whole = BigInt(digits.slice(0, -7)).toLocaleString('en-US');
  const fraction = digits.slice(-7).replace(/0+$/, '').padEnd(2, '0');
  return `${whole}.${fraction}`;
}

// Two decimals are enough to read. The ledger keeps all seven.
export const short = atoms => money(BigInt(atoms) - BigInt(atoms) % 100000n);

// The most that the approved buyers can take of a sealed order, and what they pay for it.
// `order` is what the contract returns. The rule is the contract's own: the best price first,
// and the floor is an average over all sales of the order.
export function sellable({terms, seal, book}, approved) {
  const lots = slots.map(slot => {
    const {cap, px_atoms: price, remaining_atoms: cash} = book[slot][1];
    return {slot, price, left: cash / price, sold: BigInt(cap) - cash / price};
  });
  const sold = lots.reduce((sum, lot) => sum + lot.sold, 0n);
  const paid = lots.reduce((sum, lot) => sum + lot.sold * lot.price, 0n);
  const open = lots.filter(lot => approved[lot.slot]).sort((x, y) => Number(y.price - x.price));
  for (let size = BigInt(seal[1].qty) - sold; size > 0n; size--) {
    let need = size, total = 0n;
    for (const {left, price} of open) {
      const take = left < need ? left : need;
      need -= take;
      total += take * price;
    }
    if (!need && total >= (sold + size) * terms.floor_atoms - paid) return {size, total};
  }
  return {size: 0n, total: 0n};
}
