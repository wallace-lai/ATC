use std::sync::Mutex;
use std::sync::Condvar;

// 法一：信号量
// 思路：设置三个信号量 zero_sem，even_sem，odd_sem，分别控制三个线程

#[cfg(any())]
pub struct Semaphore {
    lock: Mutex<usize>,
    cond: Condvar,
}

#[cfg(any())]
impl Semaphore {
    pub fn new(n: usize) -> Self {
        Self {
            lock: Mutex::new(n),
            cond: Condvar::new(),
        }
    }

    pub fn post(&self) {
        *self.lock.lock().unwrap() += 1;
        self.cond.notify_one();
    }

    pub fn wait(&self) {
        let mut count = self.lock.lock().unwrap();
        while *count == 0 {
            count = self.cond.wait(count).unwrap();
        }
        *count -= 1;
    }
}

#[cfg(any())]
struct ZeroEvenOdd {
    n: i32,
    zero_sem: Semaphore,
    even_sem: Semaphore,
    odd_sem: Semaphore,
}

#[cfg(any())]
impl ZeroEvenOdd {
    fn new(n: i32) -> Self {

        ZeroEvenOdd {
            n,
            zero_sem: Semaphore::new(1),
            even_sem: Semaphore::new(0),
            odd_sem: Semaphore::new(0),
        }
    }

    // printNumber(x) prints the integer x
    fn zero<F: Fn(i32)>(&self, print_number: F) {
        for i in 1..=self.n {
            self.zero_sem.wait();
            print_number(0);
            if i % 2 == 1 {
                self.odd_sem.post();
            } else {
                self.even_sem.post();
            }
        }
    }

    fn even<F: Fn(i32)>(&self, print_number: F) {
        for i in (2..=self.n).step_by(2) {
            self.even_sem.wait();
            print_number(i);
            self.zero_sem.post();
        }
    }

    fn odd<F: Fn(i32)>(&self, print_number: F) {
        for i in (1..=self.n).step_by(2) {
            self.odd_sem.wait();
            print_number(i);
            self.zero_sem.post();
        }
    }
}

// 法二：条件变量 + 状态变量
// 思路：用条件变量结合互斥锁维护一个状态变量，状态变量
// 决定下一个打印的是哪个进程

struct ZeroEvenOdd {
    n: i32,
    turn: Mutex<usize>,
    cond: Condvar,
}

impl ZeroEvenOdd {
    fn new(n: i32) -> Self {
        ZeroEvenOdd {
            n,
            // 下一个运行的是哪个线程：0（zero），1（odd），2（even）
            turn: Mutex::new(0),
            cond: Condvar::new(),
        }
    }

    // printNumber(x) prints the integer x
    fn zero<F: Fn(i32)>(&self, print_number: F) {
        for i in 1..=self.n {
            let mut turn = self.turn.lock().unwrap();
            turn = self.cond.wait_while(turn, |t| *t != 0).unwrap();
            print_number(0);
            *turn = if i % 2 == 1 { 1 } else { 2 };
            self.cond.notify_all();
        }
    }

    fn even<F: Fn(i32)>(&self, print_number: F) {
        for i in (2..=self.n).step_by(2) {
            let mut turn = self.turn.lock().unwrap();
            turn = self.cond.wait_while(turn, |t| *t != 2).unwrap();
            print_number(i);
            *turn = 0;
            self.cond.notify_all();
        }
    }

    fn odd<F: Fn(i32)>(&self, print_number: F) {
        for i in (1..=self.n).step_by(2) {
            let mut turn = self.turn.lock().unwrap();
            turn = self.cond.wait_while(turn, |t| *t != 1).unwrap();
            print_number(i);
            *turn = 0;
            self.cond.notify_all();
        }
    }
}