#if 0
// 法一：信号量
// 思路：设置三个信号量 zero_sem，even_sem，odd_sem，分别控制三个线程
// 运行时间：4ms

#include <semaphore.h>

typedef struct {
    int n;
    sem_t zero_sem;
    sem_t even_sem;
    sem_t odd_sem;
} ZeroEvenOdd;

ZeroEvenOdd* zeroEvenOddCreate(int n) {
    ZeroEvenOdd* obj = (ZeroEvenOdd*) malloc(sizeof(ZeroEvenOdd));
    obj->n = n;
    sem_init(&obj->zero_sem, 0, 1);     // 线程 A 先运行
    sem_init(&obj->even_sem, 0, 0);
    sem_init(&obj->odd_sem, 0, 0);
    return obj;
}

// You may call global function `void printNumber(int x)`
// to output "x", where x is an integer.
void printNumber(int x);

void zero(ZeroEvenOdd* obj) {
    for (int i = 1; i <= obj->n; i++) {
        sem_wait(&obj->zero_sem);
        printNumber(0);
        if (i % 2 == 1) {
            sem_post(&obj->odd_sem);
        } else {
            sem_post(&obj->even_sem);
        }
    }
}

void even(ZeroEvenOdd* obj) {
    for (int i = 1; i <= obj->n; i++) {
        if (i % 2 == 0) {
            sem_wait(&obj->even_sem);
            printNumber(i);
            sem_post(&obj->zero_sem);
        }
    }
}

void odd(ZeroEvenOdd* obj) {
    for (int i = 1; i <= obj->n; i++) {
        if (i % 2 == 1) {
            sem_wait(&obj->odd_sem);
            printNumber(i);
            sem_post(&obj->zero_sem);
        }
    }
}

void zeroEvenOddFree(ZeroEvenOdd* obj) {
    sem_destroy(&obj->zero_sem);
    sem_destroy(&obj->even_sem);
    sem_destroy(&obj->odd_sem);
    free(obj);
}
#endif

#if 0
// 法二：信号量（法一的优化版）
// 思路：避免 even() 和 odd() 中的空转
// 运行时间：3ms

#include <semaphore.h>

typedef struct {
    int n;
    sem_t zero_sem;
    sem_t even_sem;
    sem_t odd_sem;
} ZeroEvenOdd;

ZeroEvenOdd* zeroEvenOddCreate(int n) {
    ZeroEvenOdd* obj = (ZeroEvenOdd*) malloc(sizeof(ZeroEvenOdd));
    obj->n = n;
    sem_init(&obj->zero_sem, 0, 1);     // 线程 A 先运行
    sem_init(&obj->even_sem, 0, 0);
    sem_init(&obj->odd_sem, 0, 0);
    return obj;
}

// You may call global function `void printNumber(int x)`
// to output "x", where x is an integer.
void printNumber(int x);

void zero(ZeroEvenOdd* obj) {
    for (int i = 1; i <= obj->n; i++) {
        sem_wait(&obj->zero_sem);
        printNumber(0);
        if (i & 1) {
            sem_post(&obj->odd_sem);
        } else {
            sem_post(&obj->even_sem);
        }
    }
}

void even(ZeroEvenOdd* obj) {
    for (int i = 2; i <= obj->n; i += 2) {
        sem_wait(&obj->even_sem);
        printNumber(i);
        sem_post(&obj->zero_sem);
    }
}

void odd(ZeroEvenOdd* obj) {
    for (int i = 1; i <= obj->n; i += 2) {
        sem_wait(&obj->odd_sem);
        printNumber(i);
        sem_post(&obj->zero_sem);
    }
}

void zeroEvenOddFree(ZeroEvenOdd* obj) {
    sem_destroy(&obj->zero_sem);
    sem_destroy(&obj->even_sem);
    sem_destroy(&obj->odd_sem);
    free(obj);
}
#endif

// 法三：条件变量 + 状态机
// 思路：用条件变量结合互斥锁维护一个状态变量，状态变量
// 决定下一个打印的是哪个进程
// 运行时间：4ms

#include <pthread.h>

typedef struct {
    int n;
    pthread_mutex_t mtx;
    pthread_cond_t cond;
    int turn;   // 下一个运行的是哪个线程：0（zero），1（odd），2（even）
} ZeroEvenOdd;

ZeroEvenOdd* zeroEvenOddCreate(int n) {
    ZeroEvenOdd* obj = (ZeroEvenOdd*) malloc(sizeof(ZeroEvenOdd));
    obj->n = n;
    pthread_mutex_init(&obj->mtx, NULL);
    pthread_cond_init(&obj->cond, NULL);
    obj->turn = 0;  // A 进程先运行
    return obj;
}

// You may call global function `void printNumber(int x)`
// to output "x", where x is an integer.
void printNumber(int x);

void zero(ZeroEvenOdd* obj) {
    for (int i = 1; i <= obj->n; i++) {
        pthread_mutex_lock(&obj->mtx);
        while (obj->turn != 0) {
            pthread_cond_wait(&obj->cond, &obj->mtx);
        }
        printNumber(0);
        obj->turn = (i & 1) ? 1 : 2;
        pthread_cond_broadcast(&obj->cond);
        pthread_mutex_unlock(&obj->mtx);
    }
}

void even(ZeroEvenOdd* obj) {
    for (int i = 2; i <= obj->n; i += 2) {
        pthread_mutex_lock(&obj->mtx);
        while (obj->turn != 2) {
            pthread_cond_wait(&obj->cond, &obj->mtx);
        }
        printNumber(i);
        obj->turn = 0;
        pthread_cond_broadcast(&obj->cond);
        pthread_mutex_unlock(&obj->mtx);
    }
}

void odd(ZeroEvenOdd* obj) {
    for (int i = 1; i <= obj->n; i += 2) {
        pthread_mutex_lock(&obj->mtx);
        while (obj->turn != 1) {
            pthread_cond_wait(&obj->cond, &obj->mtx);
        }
        printNumber(i);
        obj->turn = 0;
        pthread_cond_broadcast(&obj->cond);
        pthread_mutex_unlock(&obj->mtx);
    }
}

void zeroEvenOddFree(ZeroEvenOdd* obj) {
    pthread_mutex_destroy(&obj->mtx);
    pthread_cond_destroy(&obj->cond);
    free(obj);
}