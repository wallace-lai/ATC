#include <stdlib.h>
#include <pthread.h>
#include <semaphore.h>

#define N 5

// 题目提供的动作回调，只声明，由评测/外部实现
void pickLeftFork(int philosopher);
void pickRightFork(int philosopher);
void eat(int philosopher);
void putLeftFork(int philosopher);
void putRightFork(int philosopher);

// 叉子编号：哲学家 p 的左叉子编号为 p，右叉子编号为 (p + 1) % N
static inline int left_fork_of(int p) { return p; }
static inline int right_fork_of(int p) { return (p + 1) % N; }

#if 0
// 法一：服务生解法（限制同时就餐人数 <= 4）
// 思路：用信号量 waiter 限制最多 4 位哲学家同时进入拿叉子阶段。5 把
// 叉子分给 4 个人，至少有一人能拿到两把，打破死锁循环等待。

typedef struct {
    sem_t waiter;   // 控制同时用餐人数，初值为 4
    pthread_mutex_t forks[N];
} DiningPhilosophers;

DiningPhilosophers *DiningPhilosophers_Create(void) {
    DiningPhilosophers *obj = (DiningPhilosophers *)malloc(sizeof(DiningPhilosophers));
    sem_init(&obj->waiter, 0, 4);
    for (int i = 0; i < N; i++) {
        pthread_mutex_init(&obj->forks[i], NULL);
    }
    return obj;
}

void DiningPhilosophers_Destroy(DiningPhilosophers *obj) {
    sem_destroy(&obj->waiter);
    for (int i = 0; i < N; i++) {
        pthread_mutex_destroy(&obj->forks[i]);
    }
    free(obj);
}

void wantsToEat(DiningPhilosophers *obj, int i) {
    int lf = left_fork_of(i);
    int rf = right_fork_of(i);

    // 先拿到就餐入场券
    sem_wait(&obj->waiter);

    // 拿起左右两把叉子，5 把叉子分给 4 个人，一定
    // 有一人可以同时拿到 2 把叉子
    pthread_mutex_lock(&obj->forks[lf]);
    pickLeftFork(i);
    pthread_mutex_lock(&obj->forks[rf]);
    pickRightFork(i);

    // 条件满足，开吃
    eat(i);

    // 归还叉子
    putRightFork(i);
    pthread_mutex_unlock(&obj->forks[rf]);
    putLeftFork(i);
    pthread_mutex_unlock(&obj->forks[lf]);

    // 离场，归还入场券
    sem_post(&obj->waiter);
}
#endif

#if 0
// 法二：奇偶编号策略
// 思路：为哲学家规定不同的拿叉顺序，例如规定偶数编号的哲学家先拿左边的叉子，
// 奇数编号的哲学家先拿右边的叉子。这样可以有效避免所有哲学家都先争抢同一侧
// 的叉子，从而破环循环等待的条件

typedef struct {
    pthread_mutex_t forks[N];
} DiningPhilosophers;

DiningPhilosophers *DiningPhilosophers_Create(void) {
    DiningPhilosophers *obj = (DiningPhilosophers *)malloc(sizeof(DiningPhilosophers));
    for (int i = 0; i < N; i++) {
        pthread_mutex_init(&obj->forks[i], NULL);
    }
    return obj;
}

void DiningPhilosophers_Destroy(DiningPhilosophers *obj) {
    for (int i = 0; i < N; i++) {
        pthread_mutex_destroy(&obj->forks[i]);
    }
    free(obj);
}

void wantsToEat(DiningPhilosophers *obj, int i) {
    int lf = left_fork_of(i);
    int rf = right_fork_of(i);

    if (i % 2 == 0) {
        // 偶数号先拿左叉再拿右叉
        pthread_mutex_lock(&obj->forks[lf]);
        pickLeftFork(i);
        pthread_mutex_lock(&obj->forks[rf]);
        pickRightFork(i);
    } else {
        // 奇数号先拿右叉再拿左叉
        pthread_mutex_lock(&obj->forks[rf]);
        pickRightFork(i);
        pthread_mutex_lock(&obj->forks[lf]);
        pickLeftFork(i);
    }

    eat(i);

    putLeftFork(i);
    pthread_mutex_unlock(&obj->forks[lf]);
    putRightFork(i);
    pthread_mutex_unlock(&obj->forks[rf]);
}
#endif

// 法三：原子性获取（同时拿起两把叉子）
// 思路：用一把全局互斥量 pickup_mutex 把拿起左右两把叉子整体保护成一个
// 原子操作。任何时刻只有一个哲学家在执行拿起两把叉子操作，从根本上消除了死锁

typedef struct {
    pthread_mutex_t forks[N];
    pthread_mutex_t pickup_mtx;
} DiningPhilosophers;

DiningPhilosophers *DiningPhilosophers_Create(void) {
    DiningPhilosophers *obj = (DiningPhilosophers *)malloc(sizeof(DiningPhilosophers));
    for (int i = 0; i < N; i++) {
        pthread_mutex_init(&obj->forks[i], NULL);
    }
    pthread_mutex_init(&obj->pickup_mtx, NULL);
    return obj;
}

void DiningPhilosophers_Destroy(DiningPhilosophers *obj) {
    for (int i = 0; i < N; i++) {
        pthread_mutex_destroy(&obj->forks[i]);
    }
    pthread_mutex_destroy(&obj->pickup_mtx);
    free(obj);
}

void wantsToEat(DiningPhilosophers *obj, int i) {
    int lf = left_fork_of(i);
    int rf = right_fork_of(i);

    // 原子地拿起两把叉子：要么两把都拿到，要么一把都拿不到
    pthread_mutex_lock(&obj->pickup_mtx);

    pthread_mutex_lock(&obj->forks[lf]);
    pickLeftFork(i);
    pthread_mutex_lock(&obj->forks[rf]);
    pickRightFork(i);

    pthread_mutex_unlock(&obj->pickup_mtx);

    eat(i);

    // 释放叉子不需要原子化：解锁不会阻塞等待
    putLeftFork(i);
    pthread_mutex_unlock(&obj->forks[lf]);
    putRightFork(i);
    pthread_mutex_unlock(&obj->forks[rf]);
}