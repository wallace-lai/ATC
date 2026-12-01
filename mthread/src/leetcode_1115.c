#if 0
// 法一：信号量
// 思路：设置两个信号量 foo 和 bar 控制执行权，初始值分别为 1
// 和 0，确保 foo 先跑

#include <semaphore.h>

typedef struct {
    int n;
    sem_t foo;
    sem_t bar;
} FooBar;

// Function declarations. Do not change or remove this line
void printFoo();
void printBar();

FooBar* fooBarCreate(int n) {
    FooBar* obj = (FooBar*) malloc(sizeof(FooBar));
    obj->n = n;
    sem_init(&obj->foo, 0, 1);  // 确保 foo 先跑
    sem_init(&obj->bar, 0, 0);
    return obj;
}

void foo(FooBar* obj) {
    
    for (int i = 0; i < obj->n; i++) {
        sem_wait(&obj->foo);    // 由于初值为 1，因此首次 sem_wait 一定是成功的
        printFoo();
        sem_post(&obj->bar);    // 唤醒 bar 线程
    }
}

void bar(FooBar* obj) {
    
    for (int i = 0; i < obj->n; i++) {
        sem_wait(&obj->bar);
        printBar();
        sem_post(&obj->foo);    // bar 打印完毕后，再次唤醒 foo
    }
}

void fooBarFree(FooBar* obj) {
    sem_destroy(&obj->foo);
    sem_destroy(&obj->bar);
    free(obj);
}
#endif

#if 0
// 法二：互斥锁 + 条件变量
// 思路：维护一个布尔标志 fooTurn，线程在条件变量上等待，直到轮到自己才继续

#include <pthread.h>

typedef struct {
    int n;
    pthread_mutex_t mtx;
    pthread_cond_t cond;
    int fooTurn;    // 1 表示轮到了 foo 线程，0 表示轮到了 bar 线程
} FooBar;

// Function declarations. Do not change or remove this line
void printFoo();
void printBar();

FooBar* fooBarCreate(int n) {
    FooBar* obj = (FooBar*) malloc(sizeof(FooBar));
    obj->n = n;
    pthread_mutex_init(&obj->mtx, NULL);
    pthread_cond_init(&obj->cond, NULL);
    obj->fooTurn = 1;
    return obj;
}

void foo(FooBar* obj) {
    
    for (int i = 0; i < obj->n; i++) {
        pthread_mutex_lock(&obj->mtx);
        while (obj->fooTurn != 1) {
            pthread_cond_wait(&obj->cond, &obj->mtx);
        }
        printFoo();
        obj->fooTurn = 0;
        pthread_cond_signal(&obj->cond);
        pthread_mutex_unlock(&obj->mtx);
    }
}

void bar(FooBar* obj) {
    
    for (int i = 0; i < obj->n; i++) {
        pthread_mutex_lock(&obj->mtx);
        while (obj->fooTurn != 0) {
            pthread_cond_wait(&obj->cond, &obj->mtx);
        }
        printBar();
        obj->fooTurn = 1;
        pthread_cond_signal(&obj->cond);
        pthread_mutex_unlock(&obj->mtx);
    }
}

void fooBarFree(FooBar* obj) {
    pthread_mutex_destroy(&obj->mtx);
    pthread_cond_destroy(&obj->cond);
    free(obj);
}
#endif

// 法三：原子操作 + 忙等
// 思路：定义一个原子布尔变量，线程在轮到自己之前循环检查并让出 CPU，这是无锁的方案

#include <sched.h>
#include <stdatomic.h>

typedef struct {
    int n;
    atomic_bool fooTurn;    // 1 表示轮到了 foo，否则是 bar
} FooBar;

// Function declarations. Do not change or remove this line
void printFoo();
void printBar();

FooBar* fooBarCreate(int n) {
    FooBar* obj = (FooBar*) malloc(sizeof(FooBar));
    obj->n = n;
    atomic_init(&obj->fooTurn, 1);
    return obj;
}

void foo(FooBar* obj) {
    
    for (int i = 0; i < obj->n; i++) {
        while (!atomic_load(&obj->fooTurn)) {
            sched_yield();  // 忙等时让出 CPU
        }
        printFoo();
        atomic_store(&obj->fooTurn, 0);
    }
}

void bar(FooBar* obj) {
    
    for (int i = 0; i < obj->n; i++) {
        while (atomic_load(&obj->fooTurn)) {
            sched_yield();
        }
        printBar();
        atomic_store(&obj->fooTurn, 1);
    }
}

void fooBarFree(FooBar* obj) {
    free(obj);
}