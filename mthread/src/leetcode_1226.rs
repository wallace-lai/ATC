
// 法一：原子性获取（同时拿起两把叉子）
use std::sync::Arc;
use std::sync::Mutex;

struct DiningPhilosophers {
    forks: [Mutex<()>; 5],
}

impl Default for DiningPhilosophers {
    fn default() -> Self {
        Self::new()
    }
}

impl DiningPhilosophers {
    fn new() -> Self {
        DiningPhilosophers {
            forks: std::array::from_fn(|_| Mutex::new(())),
        }
    }

    // Callbacks are like LeetCode: each used exactly once
    fn wants_to_eat<F1, F2, F3, F4, F5>(
        &self,
        i: i32,
        pick_left_fork: F1,
        pick_right_fork: F2,
        eat: F3,
        put_left_fork: F4,
        put_right_fork: F5,
    )
    where
        F1: FnOnce(),
        F2: FnOnce(),
        F3: FnOnce(),
        F4: FnOnce(),
        F5: FnOnce(),
    {
        let i = i as usize;
        let left = i;
        let right = (i + 1) % 5;
        let (l, r) = (left.min(right), left.max(right));

        let _l1 = self.forks[l].lock().unwrap();
        let _l2 = self.forks[r].lock().unwrap();

        pick_left_fork();
        pick_right_fork();
        eat();
        put_left_fork();
        put_right_fork();
    }
}


