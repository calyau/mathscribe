use std::cmp::Ordering;

use crate::{
    SelectionEvaluation, SeriesRow,
    calculation::text_latex,
    selection::{constant_latex, coordinates_latex},
};

// Finite binary64 magnitudes are integers in units of 2^-1074. The largest
// input has bit 2097 set. At most 4096 inputs add at most 12 carry bits.
// 34 limbs provide 2176 bits, including room for those carries.
const LIMBS: usize = 34;
const FRACTION_MASK: u64 = (1 << 52) - 1;

#[derive(Clone)]
struct Magnitude([u64; LIMBS]);

impl Magnitude {
    fn zero() -> Self {
        Self([0; LIMBS])
    }

    fn add_float(&mut self, value: f64) {
        let bits = value.to_bits();
        let exponent = ((bits >> 52) & 0x7ff) as usize;
        let fraction = bits & FRACTION_MASK;
        let (significand, shift) = if exponent == 0 {
            (fraction, 0)
        } else {
            (fraction | (1 << 52), exponent - 1)
        };
        let mut carry = u128::from(significand) << (shift % 64);
        for limb in &mut self.0[shift / 64..] {
            let sum = u128::from(*limb) + (carry & u128::from(u64::MAX));
            *limb = sum as u64;
            carry = (carry >> 64) + (sum >> 64);
            if carry == 0 {
                break;
            }
        }
        debug_assert_eq!(carry, 0);
    }

    fn compare(&self, other: &Self) -> Ordering {
        self.0.iter().rev().cmp(other.0.iter().rev())
    }

    // The caller establishes self >= other.
    fn subtract(&mut self, other: &Self) {
        let mut borrow = false;
        for (left, right) in self.0.iter_mut().zip(other.0) {
            let (difference, first) = left.overflowing_sub(right);
            let (difference, second) = difference.overflowing_sub(u64::from(borrow));
            *left = difference;
            borrow = first || second;
        }
        debug_assert!(!borrow);
    }

    // Replace the integer by its quotient and return the exact remainder.
    fn divide(&mut self, count: u64) -> u64 {
        let mut remainder = 0u128;
        for limb in self.0.iter_mut().rev() {
            let dividend = (remainder << 64) | u128::from(*limb);
            *limb = (dividend / u128::from(count)) as u64;
            remainder = dividend % u128::from(count);
        }
        remainder as u64
    }

    fn bit(&self, index: usize) -> bool {
        self.0[index / 64] & (1 << (index % 64)) != 0
    }

    fn highest_bit(&self) -> Option<usize> {
        self.0
            .iter()
            .rposition(|&limb| limb != 0)
            .map(|i| i * 64 + 63 - self.0[i].leading_zeros() as usize)
    }

    // Round (quotient + remainder/count) in units of 2^-1074.
    fn rounded_bits(&self, remainder: u64, count: u64) -> u64 {
        let highest = self.highest_bit().unwrap_or(0);
        if highest <= 52 {
            let integer = self.0[0];
            let twice = remainder * 2;
            // The bit pattern agrees with the integer number of subnormal
            // units through the first normal binade, including its carry.
            return integer + u64::from(twice > count || (twice == count && integer & 1 != 0));
        }
        let mut h = highest;
        let shift = h - 52;
        let mut significand = 0u64;
        for index in (shift..=h).rev() {
            significand = (significand << 1) | u64::from(self.bit(index));
        }
        let guard = self.bit(shift - 1);
        let sticky = remainder != 0 || (0..shift - 1).any(|i| self.bit(i));
        if guard && (sticky || significand & 1 != 0) {
            significand += 1;
            if significand == 1 << 53 {
                significand >>= 1;
                h += 1;
            }
        }
        let exponent = (h - 51) as u64;
        debug_assert!(exponent < 0x7ff);
        (exponent << 52) | (significand & FRACTION_MASK)
    }
}

pub(crate) fn exact_mean(values: impl ExactSizeIterator<Item = f64>) -> Option<f64> {
    if values.len() == 0 {
        return None;
    }
    let mut positive = Magnitude::zero();
    let mut negative = Magnitude::zero();
    let count = values.len() as u64;
    for value in values {
        if value.is_sign_negative() {
            negative.add_float(value);
        } else {
            positive.add_float(value);
        }
    }
    let (mut magnitude, sign) = match positive.compare(&negative) {
        Ordering::Equal => return Some(0.0),
        Ordering::Greater => {
            positive.subtract(&negative);
            (positive, 0)
        }
        Ordering::Less => {
            negative.subtract(&positive);
            (negative, 1u64 << 63)
        }
    };
    let remainder = magnitude.divide(count);
    Some(f64::from_bits(
        sign | magnitude.rounded_bits(remainder, count),
    ))
}

impl SelectionEvaluation {
    /// Return the number of selected rows, including repeated values.
    pub fn count(&self) -> usize {
        self.len()
    }

    /// Return the first row with the minimum selected value, if any.
    pub fn minimum(&self) -> Option<&SeriesRow> {
        self.rows().iter().reduce(|first, row| {
            if row.value() < first.value() {
                row
            } else {
                first
            }
        })
    }

    /// Return the first row with the maximum selected value, if any.
    pub fn maximum(&self) -> Option<&SeriesRow> {
        self.rows().iter().reduce(|first, row| {
            if row.value() > first.value() {
                row
            } else {
                first
            }
        })
    }

    /// Return the correctly rounded arithmetic mean of selected values.
    ///
    /// The exact sum is divided by the count and rounded once to binary64
    /// using nearest, ties to even. An exact zero sum produces positive zero.
    /// A negative nonzero mean that rounds to zero produces negative zero.
    /// An empty selection returns None.
    pub fn mean(&self) -> Option<f64> {
        exact_mean(self.rows().iter().map(SeriesRow::value))
    }

    fn reduction_prefix(&self) -> String {
        format!(
            r"D = {},\quad S = \{{n \in D \mid {}\}} = {}",
            coordinates_latex(self.domain().iter().copied()),
            self.predicate_latex(),
            coordinates_latex(self.rows().iter().map(SeriesRow::coordinate))
        )
    }

    fn result_label(&self) -> String {
        format!("{}_{{n}}", text_latex(self.id()))
    }

    /// Render the dimensionless count and the exact selection domain.
    pub fn count_latex(&self) -> String {
        format!(r"{},\quad |S| = {}", self.reduction_prefix(), self.count())
    }

    /// Render the minimum value and its first coordinate, or explicit absence.
    pub fn minimum_latex(&self) -> String {
        self.extremum_latex(self.minimum(), true)
    }

    /// Render the maximum value and its first coordinate, or explicit absence.
    pub fn maximum_latex(&self) -> String {
        self.extremum_latex(self.maximum(), false)
    }

    fn extremum_latex(&self, row: Option<&SeriesRow>, minimum: bool) -> String {
        let prefix = self.reduction_prefix();
        let Some(row) = row else {
            let name = if minimum { "minimum" } else { "maximum" };
            return format!(r"{prefix},\quad \text{{{name} undefined on empty }} S");
        };
        let op = if minimum { "min" } else { "max" };
        let label = self.result_label();
        format!(
            r"{prefix},\quad \{op}_{{n \in S}} {label} = {},\quad \min\{{n \in S \mid {label} = {}\}} = {}",
            constant_latex(row.value()),
            constant_latex(row.value()),
            row.coordinate()
        )
    }

    /// Render the arithmetic mean with its rounded binary64 value, or absence.
    pub fn mean_latex(&self) -> String {
        let prefix = self.reduction_prefix();
        match self.mean() {
            Some(value) => format!(
                r"{prefix},\quad \frac{{1}}{{|S|}} \sum_{{n \in S}} {} \approx {}",
                self.result_label(),
                constant_latex(value)
            ),
            None => format!(r"{prefix},\quad \text{{mean undefined on empty }} S"),
        }
    }
}
