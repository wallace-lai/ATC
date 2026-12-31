use std::sync::Arc;
use std::sync::Mutex;
use std::sync::Condvar;

// 法一：信号量
// 思路：设置两个信号量 foo 和 bar 控制执行权，初始值分别为 1
// 和 0，确保 foo 先跑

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

// LeetCode 中 FooBar 会由外部 Arc<FooBar> 共享给
// 两个线程，所以内部的 foo 和 bar 无需再套一层 Arc
#[cfg(any())]
struct FooBar {
    n: usize,
    foo: Semaphore,
    bar: Semaphore,
}

#[cfg(any())]
impl FooBar {
    fn new(n: usize) -> Self {
        Self {
            n,
            foo: Semaphore::new(1),
            bar: Semaphore::new(0),
        }
    }

    fn foo<F: Fn()>(&self, print_foo: F) {
        for _ in 0..self.n {
            self.foo.wait();
            print_foo();
            self.bar.post();
        }
    }

    fn bar<F: Fn()>(&self, print_bar: F) {
        for _ in 0..self.n {
            self.bar.wait();
            print_bar();
            self.foo.post();
        }
    }
}

// 法二：互斥锁 + 条件变量
// 思路：维护一个布尔标志 fooTurn，线程在条件变量上等待，直到轮到自己才继续

#[cfg(any())]
struct FooBar {
    n: usize,
    // 值为 true 表示轮到 foo 打印，false 表示轮到 bar 打印
    foo_turn: Mutex<bool>,
    cond: Condvar,
}

#[cfg(any())]
impl FooBar {
    fn new(n: usize) -> Self {
        Self {
            n,
            foo_turn: Mutex::new(true),
            cond: Condvar::new(),
        }
    }

    fn foo<F: Fn()>(&self, print_foo: F) {
        for _ in 0..self.n {
            let mut turn = self.foo_turn.lock().unwrap();
            turn = self.cond.wait_while(turn, |t| !*t).unwrap();
            print_foo();
            *turn = false;
            self.cond.notify_one();
        }
    }

    fn bar<F: Fn()>(&self, print_bar: F) {
        for _ in 0..self.n {
            let mut turn = self.foo_turn.lock().unwrap();
            turn = self.cond.wait_while(turn, |t| *t).unwrap();
            print_bar();
            *turn = true;
            self.cond.notify_one();
        }
    }
}

// 法三：原子变量 + 忙等
// 思路：定义一个原子布尔变量，线程在轮到自己之前循环检查并让出 CPU，这是无锁的方案

use std::sync::atomic::{
    AtomicBool,
    Ordering,
};

struct FooBar {
    n: usize,
    foo_turn: AtomicBool,
}

impl FooBar {
    fn new(n: usize) -> Self {
        Self {
            n,
            foo_turn: AtomicBool::new(true),
        }
    }

    fn foo<F: Fn()>(&self, print_foo: F) {
        for _ in 0..self.n {
            while !self.foo_turn.load(Ordering::Acquire) {
                // 使用 spin_loop() 会超时
                std::thread::yield_now();
            }
            print_foo();
            self.foo_turn.store(false, Ordering::Release);
        }
    }

    fn bar<F: Fn()>(&self, print_bar: F) {
        for _ in 0..self.n {
            while self.foo_turn.load(Ordering::Acquire) {
                // 使用 spin_loop() 会超时
                std::thread::yield_now();
            }
            print_bar();
            self.foo_turn.store(true, Ordering::Release);
        }
    }
}