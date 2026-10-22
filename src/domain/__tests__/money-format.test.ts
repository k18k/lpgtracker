import { fmtConsumption, fmtKm, fmtLitres, fmtPrice, fmtScaled, fmtZl, plural, toInputDecimal } from '../format';
import { costFromPrice, divRound, parseDecimal, priceFromCost, toPlainDecimal } from '../money';

const nb = (s: string) => s.replace(/ /g, ' ').replace(/−/g, '-');

describe('parseDecimal', () => {
  it.each([
    ['3,49', 3, 3490],
    ['3.49', 3, 3490],
    ['3,4999', 3, 3500],
    ['1 234,5', 2, 123_450],
    [',5', 2, 50],
    ['12', 3, 12_000],
    ['0', 2, 0],
  ])('%s at scale %d -> %d', (input, scale, out) => {
    expect(parseDecimal(input, scale)).toBe(out);
  });

  it.each(['', '.', 'abc', '1,2,3', '-5', '1e3', '3,4.5'])('rejects %p', (input) => {
    expect(parseDecimal(input, 2)).toBeNull();
  });
});

describe('money helpers', () => {
  it('rounds half away from zero', () => {
    expect(divRound(5n, 2n)).toBe(3n);
    expect(divRound(-5n, 2n)).toBe(-3n);
    expect(divRound(4n, 3n)).toBe(1n);
  });

  it('computes pump amounts and unit prices', () => {
    expect(costFromPrice(40_000, 3500)).toBe(14_000);
    expect(costFromPrice(41_230, 3490)).toBe(14_389); // 143.8927 -> 143.89
    expect(priceFromCost(14_000, 40_000)).toBe(3500);
    expect(priceFromCost(10_000, 0)).toBeNull();
  });

  it('writes plain decimals for CSV', () => {
    expect(toPlainDecimal(14_000, 2)).toBe('140.00');
    expect(toPlainDecimal(5, 3)).toBe('0.005');
    expect(toPlainDecimal(-1234, 2)).toBe('-12.34');
  });
});

describe('Polish formatting', () => {
  it('formats money with decimal comma and grouping from 5 digits', () => {
    expect(nb(fmtZl(14_000))).toBe('140,00 zł');
    expect(nb(fmtZl(123_456))).toBe('1234,56 zł');
    expect(nb(fmtZl(1_234_567))).toBe('12 345,67 zł');
    expect(nb(fmtZl(-7987))).toBe('-79,87 zł');
    expect(nb(fmtZl(7987, { sign: true }))).toBe('+79,87 zł');
    expect(nb(fmtZl(0, { sign: true }))).toBe('0,00 zł');
  });

  it('formats units', () => {
    expect(nb(fmtPrice(3490))).toBe('3,49 zł/l');
    expect(nb(fmtLitres(40_230))).toBe('40,23 l');
    expect(nb(fmtKm(450_000))).toBe('450 km');
    expect(nb(fmtKm(12_345_600, 1))).toBe('12 345,6 km');
    expect(nb(fmtConsumption(889))).toBe('8,89 l/100 km');
    expect(nb(fmtScaled(5, 3, 2))).toBe('0,01');
  });

  it('prepares input strings', () => {
    expect(toInputDecimal(3490, 3)).toBe('3,49');
    expect(toInputDecimal(3490, 3, 2)).toBe('3,49');
    expect(toInputDecimal(3000, 3, 2)).toBe('3,00');
    expect(toInputDecimal(8300, 3)).toBe('8,3');
    expect(toInputDecimal(null, 3)).toBe('');
  });

  it('pluralises in Polish', () => {
    expect(plural(1, 'tankowanie', 'tankowania', 'tankowań')).toBe('tankowanie');
    expect(plural(3, 'tankowanie', 'tankowania', 'tankowań')).toBe('tankowania');
    expect(plural(12, 'tankowanie', 'tankowania', 'tankowań')).toBe('tankowań');
    expect(plural(22, 'tankowanie', 'tankowania', 'tankowań')).toBe('tankowania');
    expect(plural(25, 'tankowanie', 'tankowania', 'tankowań')).toBe('tankowań');
  });
});
