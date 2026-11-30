// Fixed version (mirrors the patch on branch fix/verus-fresh-index):
//   next_index = max(index of every face vertex and every point) + 1   (checked)
//   each generated point takes next_index, then next_index += 1     (checked)
// Modeling: points abstracted to their `index: i64`; `None` models the
// `.expect("vertex index overflow")` panic path of the Rust code.
use vstd::prelude::*;

verus! {

pub open spec fn distinct(s: Seq<i64>) -> bool {
    forall|i: int, j: int| 0 <= i < j < s.len() ==> s[i] != s[j]
}

pub open spec fn all_below(s: Seq<i64>, n: i64) -> bool {
    forall|i: int| 0 <= i < s.len() ==> s[i] < n
}

// next_index = max(used) + 1  (0 if empty); None on overflow
fn initial_next_index(used: &Vec<i64>) -> (r: Option<i64>)
    ensures
        r matches Some(n) ==> all_below(used@, n),
        r is None ==> exists|i: int| 0 <= i < used.len() && used[i] == i64::MAX,
{
    let mut m: Option<i64> = None;
    let mut k: usize = 0;
    while k < used.len()
        invariant
            0 <= k <= used.len(),
            m matches Some(v) ==> forall|i: int| 0 <= i < k ==> used[i] <= v,
            m matches Some(v) ==> exists|i: int| 0 <= i < k && used[i] == v,
            m is None ==> k == 0,
        decreases used.len() - k,
    {
        match m {
            None => { m = Some(used[k]); }
            Some(v) => { if used[k] > v { m = Some(used[k]); } }
        }
        k += 1;
    }
    match m {
        None => Some(0),
        Some(v) => if v == i64::MAX { None } else { Some(v + 1) },
    }
}

fn push_new_point(all_points: &mut Vec<i64>, next_index: &mut i64) -> (r: Option<i64>)
    requires
        distinct(old(all_points)@),
        all_below(old(all_points)@, *old(next_index)),
    ensures
        r matches Some(new_index) ==> {
            &&& final(all_points)@ == old(all_points)@.push(new_index)
            &&& distinct(final(all_points)@)
            &&& all_below(final(all_points)@, *final(next_index))
        },
{
    let new_index = *next_index;
    if new_index == i64::MAX {
        return None;   // .expect("vertex index overflow")
    }
    *next_index = new_index + 1;
    all_points.push(new_index);
    Some(new_index)
}

// The advancing-front loop may create many points; freshness is preserved.
fn generate_points(all_points: &mut Vec<i64>, count: usize) -> (ok: bool)
    requires
        distinct(old(all_points)@),
    ensures
        ok ==> distinct(final(all_points)@),
        ok ==> final(all_points).len() == old(all_points).len() + count,
{
    let mut next_index = match initial_next_index(all_points) {
        Some(n) => n,
        None => return false,
    };
    let mut c: usize = 0;
    while c < count
        invariant
            0 <= c <= count,
            distinct(all_points@),
            all_below(all_points@, next_index),
            all_points.len() == old(all_points).len() + c,
        decreases count - c,
    {
        match push_new_point(all_points, &mut next_index) {
            Some(_) => {}
            None => return false,
        }
        c += 1;
    }
    true
}

fn main() {}

} // verus!
