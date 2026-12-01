#if 0
// 法一：信号量
// 时间：4ms
// 信号量的 sem_wait 在条件不满足时会主动让出 CPU，进入内核态休眠，
// 直到被 sem_post 唤醒，避免了毫无意义的 CPU 空转。

#include <stdio.h>
#include <semaphore.h>

typedef struct {
    sem_t sem_first_done;   // 通知 second 可执行
    sem_t sem_second_done;  // 通知 third 可执行    
} Foo;

// Function Declaration, do not remove
void printFirst();
void printSecond();
void printThird();

Foo* fooCreate() {
    Foo* obj = (Foo*) malloc(sizeof(Foo));
    // 第二个参数 0 表示线程间共享，第三个参数为初始值
    sem_init(&obj->sem_first_done, 0, 0);
    sem_init(&obj->sem_second_done, 0, 0);   
    return obj;
}

void first(Foo* obj) {
    printFirst();
    // V 操作：释放资源，唤醒等待的 second 线程
    sem_post(&obj->sem_first_done);
}

void second(Foo* obj) {
    // P 操作：等待 first 执行完成
    sem_wait(&obj->sem_first_done);
    printSecond();
    // V 操作：释放资源，唤醒等待的 third 线程
    sem_post(&obj->sem_second_done);
}

void third(Foo* obj) {
    // P 操作：等待 second 执行完成
    sem_wait(&obj->sem_second_done);
    printThird();
}

void fooFree(Foo* obj) {
    sem_destroy(&obj->sem_first_done);
    sem_destroy(&obj->sem_second_done);
    free(obj);
}

#endif

#if 0
// 法二：互斥锁 + 条件变量
// 时间：2ms
// 思路：维护一个共享的进度变量（比如 step），并配合条件变量让线程
// 在进度未到时睡眠等待，在进度更新后被广播唤醒。

#include <pthread.h>
typedef struct {
    pthread_mutex_t lock;
    pthread_cond_t cond;
    int step;   // 1：等待 first；2：等待 second；3：等待third
} Foo;

// Function Declaration, do not remove
void printFirst();
void printSecond();
void printThird();

Foo* fooCreate() {
    Foo* obj = (Foo*) malloc(sizeof(Foo));
    pthread_mutex_init(&obj->lock, NULL);
    pthread_cond_init(&obj->cond, NULL);
    obj->step = 1;
    return obj;
}

void first(Foo* obj) {
    pthread_mutex_lock(&obj->lock);
    printFirst();
    obj->step = 2;
    // first 打印完后唤醒所有等待者
    pthread_cond_broadcast(&obj->cond);
    pthread_mutex_unlock(&obj->lock);
}

void second(Foo* obj) {
    pthread_mutex_lock(&obj->lock);
    // 凡是使用条件变量，等待条件永远要
    // 使用 while 循环包裹，以防止虚假唤醒
    while (obj->step < 2) {
        pthread_cond_wait(&obj->cond, &obj->lock);
    }
    printSecond();
    obj->step = 3;
    pthread_cond_broadcast(&obj->cond);
    pthread_mutex_unlock(&obj->lock);
}

void third(Foo* obj) {
    pthread_mutex_lock(&obj->lock);
    while (obj->step < 3) {
        pthread_cond_wait(&obj->cond, &obj->lock);
    }
    printThird();
    pthread_mutex_unlock(&obj->lock);
}

void fooFree(Foo* obj) {
    pthread_cond_destroy(&obj->cond);
    pthread_mutex_destroy(&obj->lock);
    free(obj);
}

#endif

// 法三：原子操作 + 忙等待
// 时间：151ms
// 思路：这种思路不涉及睡眠，而是让线程在一个循环中不断地检查一个原子变量
// 或者 volatile 变量的值，直到条件满足。
// 具体到本题，可以维护一个 stage 变量，各个线程通过自旋等待 stage 变
// 成自己的值

#include <stdlib.h>
#include <stdatomic.h>
#include <sched.h>  /* sched_yield() 可选 */

typedef struct {
    // 进度
    // 1 - 等待 first
    // 2 - 等待 second
    // 3 - 等待 third
    atomic_int stage;
} Foo;

// Function Declaration, do not remove
void printFirst();
void printSecond();
void printThird();

Foo* fooCreate() {
    Foo* obj = (Foo*) malloc(sizeof(Foo));
    atomic_init(&obj->stage, 1);
    return obj;
}

void first(Foo* obj) {
    printFirst();
    // 发布进度 2
    // release 保证 printFirst 的效果先于本 store 对其他线程可见
    atomic_store_explicit(&obj->stage, 2, memory_order_release);
}

void second(Foo* obj) {
    // 自旋等待进度到达 2
    while (atomic_load_explicit(&obj->stage, memory_order_acquire) != 2) {
        sched_yield();  // 让出 CPU，去掉此行为即为纯忙等待
    }
    printSecond();
    atomic_store_explicit(&obj->stage, 3, memory_order_release);
}

void third(Foo* obj) {
    // 自旋等待进度到达 3
    while (atomic_load_explicit(&obj->stage, memory_order_acquire) != 3) {
        sched_yield();
    }
    printThird();
}

void fooFree(Foo* obj) {
    free(obj);
}