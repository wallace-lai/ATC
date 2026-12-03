#if 0
// 法一：信号量控流 + 屏障聚合
// 思路：
// 1. 信号量控制进场：确保任意时刻，最多只有 2 个 H 和 1 个 O 能通过信号量
// 2. 屏障等待集结：通过的线程在屏障处等待。屏障的阈值设置为 3，意味着必须
// 凑齐 2H + O 共三个线程，屏障才会放行
// 运行时间：9ms，击败100%

#include <pthread.h>
#include <semaphore.h>

typedef struct {
    sem_t h_sem;    // 控制氢线程的进入
    sem_t o_sem;    // 控制氧线程的进入
    pthread_barrier_t barrier;  // 屏障，等待 3 个线程
} H2O;

void releaseHydrogen();
void releaseOxygen();

H2O* h2oCreate() {
    H2O* obj = (H2O*) malloc(sizeof(H2O));
    sem_init(&obj->h_sem, 0, 2);    // 初始允许 2 个氢线程进入
    sem_init(&obj->o_sem, 0, 1);    // 初始允许 1 个氧线程进入
    pthread_barrier_init(&obj->barrier, NULL, 3);
    return obj;
}

void hydrogen(H2O* obj) {
    // 1. 获取 H 的通行证，最多2个能同时通过
    sem_wait(&obj->h_sem);

    // 2. 在屏障处等待，直到凑齐 2 个 H 和 1 个 O
    pthread_barrier_wait(&obj->barrier);

    // 3. 全员到齐，执行打印（注意：打印操作应放在锁以外并行执行）
    releaseHydrogen();

    // 4. 归还 H 的通行证，允许后续的 H 线程进入
    sem_post(&obj->h_sem);
}

void oxygen(H2O* obj) {
    sem_wait(&obj->o_sem);
    pthread_barrier_wait(&obj->barrier);
    releaseOxygen();
    sem_post(&obj->o_sem);
}

void h2oFree(H2O* obj) {
    sem_destroy(&obj->h_sem);
    sem_destroy(&obj->o_sem);
    pthread_barrier_destroy(&obj->barrier);
    free(obj);
}
#endif

#if 0
// 法二：信号量 + 原子计数器
// 思路：
// 1. h_sem 初始值为 2，保证最多只有 2 个 H 线程能同时进入
// 2. o_sem 初始值为 0，让 O 线程一开始就阻塞等待
// 3. 原子变量 h_count 记录当前已经到达的 H 线程数，第二个到达的 H 线程
// 通知 O 线程
// 运行时间：8ms，击败100%

#include <semaphore.h>
#include <stdatomic.h>

typedef struct {
    sem_t h_sem;    // 控制 H 线程准入（初值为 2）
    sem_t o_sem;    // 控制 O 线程准入（初值为 0）
    atomic_int h_count; // 当前这组已到达的 H 线程数量
} H2O;

void releaseHydrogen();
void releaseOxygen();

H2O* h2oCreate() {
    H2O* obj = (H2O*) malloc(sizeof(H2O));
    sem_init(&obj->h_sem, 0, 2);
    sem_init(&obj->o_sem, 0, 0);
    atomic_init(&obj->h_count, 0);
    return obj;
}

void hydrogen(H2O* obj) {
    // 1. 获取 H 令牌（最多 2 个）
    sem_wait(&obj->h_sem);
    
    // 2. 输出 H
    releaseHydrogen();

    // 3. 原子自增 H 线程数量并获取旧值
    int old = atomic_fetch_add(&obj->h_count, 1);
    if (old == 1) {
        // 如果是第 2 个 H 线程，则需要将 O 线程唤醒
        atomic_store(&obj->h_count, 0);
        sem_post(&obj->o_sem);
    }
}

void oxygen(H2O* obj) {
    // 1. 等待 O 令牌
    sem_wait(&obj->o_sem);
    
    // 2. 输出 O
    releaseOxygen();

    // 3. 输出 O 完毕后释放 2 个 H 令牌，开启下一组的打印
    sem_post(&obj->h_sem);
    sem_post(&obj->h_sem);
}

void h2oFree(H2O* obj) {
    sem_destroy(&obj->h_sem);
    sem_destroy(&obj->o_sem);
    free(obj);
}
#endif

#if 0
// 法三：互斥锁 + 条件变量
// 思路：使用一个互斥锁保护共享状态，用条件变量进行等待/通知
// 1. 共享变量 h_count 记录已到达的 H 线程数量
// 2. H 线程等待条件 h_count < 2，满足后自增并输出
// 3. O 线程等待条件 h_count ==2，满足后输出并把计数器重置为 0
// 运行时间：0ms，击败100%

#include <pthread.h>

typedef struct {
    pthread_mutex_t mtx;
    pthread_cond_t cond;
    int h_count;
} H2O;

void releaseHydrogen();
void releaseOxygen();

H2O* h2oCreate() {
    H2O* obj = (H2O*) malloc(sizeof(H2O));
    pthread_mutex_init(&obj->mtx, NULL);
    pthread_cond_init(&obj->cond, NULL);
    obj->h_count = 0;
    return obj;
}

void hydrogen(H2O* obj) {
    pthread_mutex_lock(&obj->mtx);
    while (obj->h_count >= 2) {
        // 等待直到本组 H 线程不足 2 个为止
        pthread_cond_wait(&obj->cond, &obj->mtx);
    }
    releaseHydrogen();
    obj->h_count++;
    // 唤醒所有等待者，O 线程也可能被唤醒
    pthread_cond_broadcast(&obj->cond);
    pthread_mutex_unlock(&obj->mtx);
}

void oxygen(H2O* obj) {
    pthread_mutex_lock(&obj->mtx);
    while (obj->h_count != 2) {
        // 等待直到 2 个 H 线程已经到齐
        pthread_cond_wait(&obj->cond, &obj->mtx);
    }
    releaseOxygen();
    // 重置，开始新的一轮打印
    obj->h_count = 0;
    pthread_cond_broadcast(&obj->cond);
    pthread_mutex_unlock(&obj->mtx);
}

void h2oFree(H2O* obj) {
    pthread_mutex_destroy(&obj->mtx);
    pthread_cond_destroy(&obj->cond);
    free(obj);
}
#endif

// 法四：原子操作 + 自旋等待
// 思路：用两个原子变量 h_num 和 o_num 分别表示剩余可用的 H 配额和 O 配额
// 1. 初始 h_num = 2， o_num = 0
// 2. H 线程自旋等待 h_num > 0，然后输出，h_num--；
// 当 h_num 减到 0 时，将 o_num 设为1
// 3. O 线程自旋等待 o_num > 0，然后输出，o_num--；
// 当 o_num 减到 0 时，将 h_num 重置为2
// 运行时间：6ms，击败100%

#include <sched.h>
#include <stdatomic.h>

typedef struct {
    atomic_int h_num;
    atomic_int o_num;
} H2O;

void releaseHydrogen();
void releaseOxygen();

H2O* h2oCreate() {
    H2O* obj = (H2O*) malloc(sizeof(H2O));
    atomic_init(&obj->h_num, 2);
    atomic_init(&obj->o_num, 0);
    return obj;
}

void hydrogen(H2O* obj) {
    while (atomic_load(&obj->h_num) == 0) {
        sched_yield();  // 让出 CPU，避免忙等饿死其他线程
    }
    releaseHydrogen();
    int rem = atomic_fetch_sub(&obj->h_num, 1) - 1;
    if (rem == 0) {
        atomic_store(&obj->o_num, 1);
    }
}

void oxygen(H2O* obj) {
    while (atomic_load(&obj->o_num) == 0) {
        sched_yield();
    }
    releaseOxygen();
    atomic_fetch_sub(&obj->o_num, 1);
    atomic_store(&obj->h_num, 2);
}

void h2oFree(H2O* obj) {
    free(obj);
}