pub fn plus_one(mut digits: Vec<i32>) -> Vec<i32> {
    if digits
        .iter_mut()
        .rev()
        .find_map(|d| {
            if *d == 9 {
                *d = 0;
                // keep going, digit was 9 and created a carry
                None
            } else {
                *d += 1;
                // stop, the digit absorbed the carry
                Some(())
            }
        })
        .is_none()
    {
        // all digits were 9
        digits.insert(0, 1);
    }
    digits
}

pub fn my_sqrt(x: i32) -> i32 {
    todo!()
}

use std::cmp::Ordering;

fn two_sum(nums: &[i32], target: i32) -> Option<(usize, usize)> {
    let mut indexed: Vec<(i32, usize)> = nums.iter().enumerate().map(|(i, &v)| (v, i)).collect(); // DIRTY DIRTYYY MUTABILITY
    indexed.sort_by_key(|&(v, _)| v);
    let mut f: usize = 0;
    let mut e: usize = indexed.len() - 1; // integers and indexed have the same length
    while f < e {
        match indexed
            .get(f)
            .expect("f num GONE")
            .0
            .saturating_add(indexed.get(e).expect("e num ALSO GONE").0)
            .cmp(&target)
        {
            Ordering::Less => {
                f = f.saturating_add(1);
            }
            Ordering::Equal => {
                return Some((
                    indexed.get(f).expect("value at f disappeared somehow").1,
                    indexed.get(e).expect("curse mutability").1,
                ));
            }
            Ordering::Greater => {
                e = e.saturating_sub(1);
            }
        }
    }
    None
}

/// a non-idiomatic nor satisfying solution for leetcode because leetcode's parameters are stupid
/// ideally, nums should be &[i32] and the return type should be Option<(usize, usize)>
fn two_sum_leet(nums: Vec<i32>, target: i32) -> Vec<i32> {
    let mut indexed: Vec<(i32, usize)> = nums.iter().enumerate().map(|(i, &v)| (v, i)).collect(); // DIRTY DIRTYYY MUTABILITY
    indexed.sort_by_key(|&(v, _)| v);
    let mut f: i32 = 0;
    let mut e: i32 = (indexed.len() - 1) as i32; // integers and indexed have the same length
    while f < e {
        match indexed
            .get(f as usize)
            .expect("f num GONE")
            .0
            .saturating_add(indexed.get(e as usize).expect("e num ALSO GONE").0)
            .cmp(&target)
        {
            Ordering::Less => {
                f = f.saturating_add(1);
            }
            Ordering::Equal => {
                return vec![
                    indexed
                        .get(f as usize)
                        .expect("value at f disappeared somehow")
                        .1
                        .try_into()
                        .unwrap_or(0) as i32,
                    indexed
                        .get(e as usize)
                        .expect("curse mutability")
                        .1
                        .try_into()
                        .unwrap_or(0) as i32,
                ];
            }
            Ordering::Greater => {
                e = e.saturating_sub(1);
            }
        }
    }
    vec![]
}

pub fn minimum_total_lazy(triangle: Vec<Vec<i32>>) -> i32 {
    let mut i: usize = 0;
    triangle
        .iter()
        .flat_map(|row| {
            let result = row.into_iter().min();
            result
        })
        .sum()
}
pub fn minimum_total(triangle: Vec<Vec<i32>>) -> i32 {
    triangle
        .into_iter()
        .rev()
        .fold(Vec::new(), |acc, row| {
            println!("{:?}", acc);
            if acc.is_empty() {
                row
            } else {
                row.iter()
                    .enumerate()
                    .map(|(i, num)| {
                        num + acc
                            .get(i)
                            .expect("nothing exists at i")
                            .min(acc.get(i + 1).expect("nothing exists at i + 1"))
                    })
                    .collect()
            }
        })
        .into_iter()
        .next()
        .unwrap()
}
/*
 *   -1
 *   2 3
 * 1 -1 -3
 */
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn min_t_clas() {
        let tringle = vec![vec![2], vec![3, 4], vec![6, 5, 7], vec![4, 1, 8, 3]];
        assert_eq!(minimum_total(tringle), 11)
    }
    #[test]
    fn min_t_leet() {
        let tringle = vec![vec![-1], vec![2, 3], vec![1, -1, -3]];
        assert_eq!(minimum_total(tringle), -1)
    }
}
fn min_t_clas() {
    let tringle = vec![vec![2], vec![3, 4], vec![6, 5, 7], vec![4, 1, 8, 3]];
    assert_eq!(minimum_total(tringle), 11)
}
fn main() {
    min_t_clas();
}
