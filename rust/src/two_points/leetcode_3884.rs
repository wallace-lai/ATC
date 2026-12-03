struct Solution;

impl Solution {
    pub fn first_matching_index(s: String) -> i32 {
        let mut l = 0;
        let mut r = s.len() - 1;
        while l <= r {
            if s.as_bytes()[l] == s.as_bytes()[r] {
                return l as _;
            } else {
                l += 1;
                r -= 1;
            }
        }

        -1
    }
}