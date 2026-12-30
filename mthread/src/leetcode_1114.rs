use std::sync::Arc;
use std::sync::Mutex;
use std::sync::Condvar;

// 法一：互斥锁 + 条件变量
// 思路：维护一个共享的进度变量（比如step），并配合条件变量让线程
// 在进度未到时睡眠等待，在进度更新后被广播唤醒

#[cfg(any())]
struct Foo {
    data: Arc<(Mutex<i32>, Condvar)>
}

#[cfg(any())]
impl Foo {
    fn new() -> Self {
        Foo {
            data: Arc::new((Mutex::new(1), Condvar::new()))
        }
    }

    fn first<F: FnOnce()>(&self, print_first: F) {
        let (lock, cond) = &*self.data;
        let mut step = lock.lock().unwrap();
        step = cond.wait_while(step, |s| *s != 1).unwrap();
        print_first();
        *step = 2;
        cond.notify_all();
    }

    fn second<F: FnOnce()>(&self, print_second: F) {
        let (lock, cond) = &*self.data;
        let mut step = lock.lock().unwrap();
        step = cond.wait_while(step, |s| *s != 2).unwrap();
        print_second();
        *step = 3;
        cond.notify_all();
    }

    fn third<F: FnOnce()>(&self, print_third: F) {
        let (lock, cond) = &*self.data;
        let mut _step = lock.lock().unwrap();
        _step = cond.wait_while(_step, |s| *s != 3).unwrap();
        print_third();
    }
}

// 法二：信号量
// 思路：线程1打印完毕后 V 操作唤醒线程2，线程2打印完毕后 V 操作唤醒线程3

pub struct Semaphore {
    data: Arc<(Mutex<usize>, Condvar)>
}

impl Semaphore {
    pub fn new(n: usize) -> Self {
        Self {
            data: Arc::new((
                Mutex::new(n),
                Condvar::new(),
            ))
        }
    }

    pub fn post(&self) {
        let (lock, cond) = &*self.data;
        {
            let mut count = lock.lock().unwrap();
            *count += 1;
        }
        cond.notify_one();
    }

    pub fn wait(&self) {
        let (lock, cond) = &*self.data;
        let mut count = lock.lock().unwrap();
        while *count == 0 {
            count = cond.wait(count).unwrap();
        }
        *count -= 1;
    }
}

struct Foo {
    sem_first_done: Semaphore,
    sem_second_done: Semaphore,
}

impl Foo {
    fn new() -> Self {
        Foo {
            sem_first_done: Semaphore::new(0),
            sem_second_done: Semaphore::new(0),
        }
    }

    fn first<F>(&self, print_first: F)
    where
        F: FnOnce(),
    {
        print_first();
        self.sem_first_done.post();
    }

    fn second<F>(&self, print_second: F)
    where
        F: FnOnce(),
    {
        self.sem_first_done.wait();
        print_second();
        self.sem_second_done.post();
    }

    fn third<F>(&self, print_third: F)
    where
        F: FnOnce(),
    {
        self.sem_second_done.wait();
        print_third();
    }
}