struct Solution;

impl Solution {
    #[cfg(any())]
    // 法一：双指针
    // 思路：通过交换把 0 交换到数组末尾了
    pub fn move_zeroes(nums: &mut Vec<i32>) {
        let mut write = 0;
        for read in 0..nums.len() {
            if nums[read] != 0 {
                nums.swap(write, read);
                write += 1;
            }
        }
    }

    // 法二：双指针
    // 思路：把所有非 0 元素按序拷贝到数组前面，后面的内容填 0 即可
    pub fn move_zeroes(nums: &mut Vec<i32>) {
        let mut write = 0;
        for read in 0..nums.len() {
            if nums[read] != 0 {
                nums[write] = nums[read];
                write += 1;
            }
        }

        while write < nums.len() {
            nums[write] = 0;
            write += 1;
        }
    }
}