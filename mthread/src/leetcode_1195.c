#if 0
// 法一：中心调度信号量
// 思路：维护四个信号量控制 fizz、buzz、fizzbuzz 以及 number 三个线程。
// 1. 线程 number 除了打印数字以外还负责唤醒以上三个线程
// 2. 以上三个线程打印完毕后再唤醒 number 线程
// 3. number 线程充当了中心调度者
// 运行时间：3ms，击败80%

#include <semaphore.h>

typedef struct {
    int n;
    sem_t sem_fizz;     // 控制 fizz 线程，初值为 0
    sem_t sem_buzz;     // 控制 buzz 线程，初值为 0
    sem_t sem_fizzbuzz; // 控制 fizzbuzz 线程，初值为 0
    sem_t sem_number;   // 控制 number 线程，初值为 0
} FizzBuzz;

FizzBuzz* fizzBuzzCreate(int n) {
    FizzBuzz* obj = (FizzBuzz*) malloc(sizeof(FizzBuzz));
    obj->n = n;
    sem_init(&obj->sem_fizz, 0, 0);
    sem_init(&obj->sem_buzz, 0, 0);
    sem_init(&obj->sem_fizzbuzz, 0, 0);
    sem_init(&obj->sem_number, 0, 0);
    return obj;
}

// Don't change the following declarations
void printNumber(int a);
void printFizz();
void printBuzz();
void printFizzBuzz();

// printFizz() outputs "fizz".
void fizz(FizzBuzz* obj) {
    for (int i = 3; i <= obj->n; i += 3) {
        if (i % 5 == 0) { continue; }
        sem_wait(&obj->sem_fizz);
        printFizz();
        sem_post(&obj->sem_number);
    }
}

// printBuzz() outputs "buzz".
void buzz(FizzBuzz* obj) {
    for (int i = 5; i <= obj->n; i += 5) {
        if (i % 3 == 0) { continue; }
        sem_wait(&obj->sem_buzz);
        printBuzz();
        sem_post(&obj->sem_number);
    }
}

// printFizzBuzz() outputs "fizzbuzz".
void fizzbuzz(FizzBuzz* obj) {
    for (int i = 15; i <= obj->n; i += 15) {
        sem_wait(&obj->sem_fizzbuzz);
        printFizzBuzz();
        sem_post(&obj->sem_number);
    }
}

// You may call global function `void printNumber(int x)`
// to output "x", where x is an integer.
void number(FizzBuzz* obj) {
    for (int i = 1; i <= obj->n; i++) {
        int r3 = i % 3;
        int r5 = i % 5;
        if (r3 == 0 && r5 == 0) {
            sem_post(&obj->sem_fizzbuzz);
            sem_wait(&obj->sem_number);
        } else if (r3 == 0) {
            sem_post(&obj->sem_fizz);
            sem_wait(&obj->sem_number);
        } else if (r5 == 0) {
            sem_post(&obj->sem_buzz);
            sem_wait(&obj->sem_number);
        } else {
            printNumber(i);
        }
    }
}

void fizzBuzzFree(FizzBuzz* obj) {
    sem_destroy(&obj->sem_fizz);
    sem_destroy(&obj->sem_buzz);
    sem_destroy(&obj->sem_fizzbuzz);
    sem_destroy(&obj->sem_number);
    free(obj);
}
#endif

#if 0
// 法二：链式令牌信号量
// 思路：不再设置中心调度者，每个线程打印完毕后，根据 curr + 1 的值
// 直接把信号量 post 给下一个应该执行的线程
// 运行时间：3ms，击败80%

#include <pthread.h>
#include <semaphore.h>

typedef struct {
    int n;
    sem_t sem_fizz;
    sem_t sem_buzz;
    sem_t sem_fizzbuzz;
    sem_t sem_number;
    int curr;
    // 保护 curr 和 nextTurn 的判断
    pthread_mutex_t lock;
} FizzBuzz;

// 由当前持有令牌的线程调用：把 curr 推进到 curr + 1 并把令牌交给正确的线程
static void nextTurn(FizzBuzz *obj) {
    if (obj->curr > obj->n) {
        // 超出范围，全部唤醒，各个线程结束打印
        sem_post(&obj->sem_fizz);
        sem_post(&obj->sem_buzz);
        sem_post(&obj->sem_fizzbuzz);
        sem_post(&obj->sem_number);
        return;
    }
    if (obj->curr % 15 == 0) {
        sem_post(&obj->sem_fizzbuzz);
    } else if (obj->curr % 3 == 0) {
        sem_post(&obj->sem_fizz);
    } else if (obj->curr % 5 == 0) {
        sem_post(&obj->sem_buzz);
    } else {
        sem_post(&obj->sem_number);
    }
}

FizzBuzz* fizzBuzzCreate(int n) {
    FizzBuzz* obj = (FizzBuzz*) malloc(sizeof(FizzBuzz));
    obj->n = n;
    sem_init(&obj->sem_fizz, 0, 0);
    sem_init(&obj->sem_buzz, 0, 0);
    sem_init(&obj->sem_fizzbuzz, 0, 0);
    sem_init(&obj->sem_number, 0, 1);   // 确保 number 线程先运行
    obj->curr = 1;
    pthread_mutex_init(&obj->lock, NULL);
    return obj;
}

// Don't change the following declarations
void printNumber(int a);
void printFizz();
void printBuzz();
void printFizzBuzz();

// printFizz() outputs "fizz".
void fizz(FizzBuzz* obj) {
    while (1) {
        sem_wait(&obj->sem_fizz);
        pthread_mutex_lock(&obj->lock);
        if (obj->curr > obj->n) {
            pthread_mutex_unlock(&obj->lock);
            break;
        }
        printFizz();
        obj->curr++;
        nextTurn(obj);
        pthread_mutex_unlock(&obj->lock);
    }
}

// printBuzz() outputs "buzz".
void buzz(FizzBuzz* obj) {
    while (1) {
        sem_wait(&obj->sem_buzz);
        pthread_mutex_lock(&obj->lock);
        if (obj->curr > obj->n) {
            pthread_mutex_unlock(&obj->lock);
            break;
        }
        printBuzz();
        obj->curr++;
        nextTurn(obj);
        pthread_mutex_unlock(&obj->lock);
    }
}

// printFizzBuzz() outputs "fizzbuzz".
void fizzbuzz(FizzBuzz* obj) {
    while (1) {
        sem_wait(&obj->sem_fizzbuzz);
        pthread_mutex_lock(&obj->lock);
        if (obj->curr > obj->n) {
            pthread_mutex_unlock(&obj->lock);
            break;
        }
        printFizzBuzz();
        obj->curr++;
        nextTurn(obj);
        pthread_mutex_unlock(&obj->lock);
    }
}

// You may call global function `void printNumber(int x)`
// to output "x", where x is an integer.
void number(FizzBuzz* obj) {
    while (1) {
        sem_wait(&obj->sem_number);
        pthread_mutex_lock(&obj->lock);
        if (obj->curr > obj->n) {
            pthread_mutex_unlock(&obj->lock);
            break;
        }
        printNumber(obj->curr);
        obj->curr++;
        nextTurn(obj);
        pthread_mutex_unlock(&obj->lock);
    }
}

void fizzBuzzFree(FizzBuzz* obj) {
    sem_destroy(&obj->sem_fizz);
    sem_destroy(&obj->sem_buzz);
    sem_destroy(&obj->sem_fizzbuzz);
    sem_destroy(&obj->sem_number);
    pthread_mutex_destroy(&obj->lock);
    free(obj);
}
#endif

#if 0
// 法三：条件变量 + 互斥锁
// 思路：设置一个共享的 currNum（当前轮到谁），四个线程在同一个锁和条件变量
// 上等待，谁发现 currNum 符合自己的条件，设就打印并推进 currNum，然后广播
// 唤醒其他线程重新检查
// 运行时间：1ms，击败80%

#include <pthread.h>

typedef struct {
    int n;
    int curr;
    pthread_mutex_t mtx;
    pthread_cond_t cond;
} FizzBuzz;

FizzBuzz* fizzBuzzCreate(int n) {
    FizzBuzz* obj = (FizzBuzz*) malloc(sizeof(FizzBuzz));
    obj->n = n;
    obj->curr = 1;
    pthread_mutex_init(&obj->mtx, NULL);
    pthread_cond_init(&obj->cond, NULL);
    return obj;
}

// Don't change the following declarations
void printNumber(int a);
void printFizz();
void printBuzz();
void printFizzBuzz();

void fizz(FizzBuzz* obj) {
    pthread_mutex_lock(&obj->mtx);
    while (1) {
        while (obj->curr <= obj->n &&
            !(obj->curr % 3 == 0 && obj->curr % 5 != 0)) {
            pthread_cond_wait(&obj->cond, &obj->mtx);
        }

        if (obj->curr > obj->n) break;

        printFizz();
        ++obj->curr;
        pthread_cond_broadcast(&obj->cond);
    }
    pthread_mutex_unlock(&obj->mtx);
}

void buzz(FizzBuzz* obj) {
    pthread_mutex_lock(&obj->mtx);
    while (1) {
        while (obj->curr <= obj->n &&
            !(obj->curr % 5 == 0 && obj->curr % 3 != 0)) {
            pthread_cond_wait(&obj->cond, &obj->mtx);
        }

        if (obj->curr > obj->n) break;

        printBuzz();
        ++obj->curr;
        pthread_cond_broadcast(&obj->cond);
    }
    pthread_mutex_unlock(&obj->mtx);
}

void fizzbuzz(FizzBuzz* obj) {
    pthread_mutex_lock(&obj->mtx);
    while (1) {
        while (obj->curr <= obj->n && obj->curr % 15 != 0) {
            pthread_cond_wait(&obj->cond, &obj->mtx);
        }

        if (obj->curr > obj->n) break;

        printFizzBuzz();
        ++obj->curr;
        pthread_cond_broadcast(&obj->cond);
    }
    pthread_mutex_unlock(&obj->mtx);
}

void number(FizzBuzz* obj) {
    pthread_mutex_lock(&obj->mtx);
    while (1) {
        while (obj->curr <= obj->n &&
            (obj->curr % 3 == 0 || obj->curr % 5 == 0)) {
            pthread_cond_wait(&obj->cond, &obj->mtx);
        }

        if (obj->curr > obj->n) break;

        printNumber(obj->curr);
        ++obj->curr;
        pthread_cond_broadcast(&obj->cond);
    }
    pthread_mutex_unlock(&obj->mtx);
}

void fizzBuzzFree(FizzBuzz* obj) {
    pthread_mutex_destroy(&obj->mtx);
    pthread_cond_destroy(&obj->cond);
    free(obj);
}
#endif

#if 0
// 法四：原子变量 + 自旋等待
// 思路：curr 变成原子变量，每个线程反复读取 curr，只有匹配的线程负责打印
// 运行时间：2ms，击败80%

#include <sched.h>
#include <stdatomic.h>

typedef struct {
    int n;
    atomic_int curr;
} FizzBuzz;

FizzBuzz* fizzBuzzCreate(int n) {
    FizzBuzz* obj = (FizzBuzz*) malloc(sizeof(FizzBuzz));
    obj->n = n;
    atomic_init(&obj->curr, 1);
    return obj;
}

// Don't change the following declarations
void printNumber(int a);
void printFizz();
void printBuzz();
void printFizzBuzz();

// printFizz() outputs "fizz".
void fizz(FizzBuzz* obj) {
    while (1) {
        int c = atomic_load_explicit(&obj->curr, memory_order_acquire);
        if (c > obj->n) { return; }

        if (c % 3 == 0 && c % 5 != 0) {
            printFizz();
            atomic_store_explicit(&obj->curr, c + 1, memory_order_release);
        } else {
            sched_yield();
        }
    }
}

// printBuzz() outputs "buzz".
void buzz(FizzBuzz* obj) {
    while (1) {
        int c = atomic_load_explicit(&obj->curr, memory_order_acquire);
        if (c > obj->n) { return; }

        if (c % 5 == 0 && c % 3 != 0) {
            printBuzz();
            atomic_store_explicit(&obj->curr, c + 1, memory_order_release);
        } else {
            sched_yield();
        }
    }
}

// printFizzBuzz() outputs "fizzbuzz".
void fizzbuzz(FizzBuzz* obj) {
    while (1) {
        int c = atomic_load_explicit(&obj->curr, memory_order_acquire);
        if (c > obj->n) { return; }

        if (c % 15 == 0) {
            printFizzBuzz();
            atomic_store_explicit(&obj->curr, c + 1, memory_order_release);
        } else {
            sched_yield();
        }
    }
}

// You may call global function `void printNumber(int x)`
// to output "x", where x is an integer.
void number(FizzBuzz* obj) {
    while (1) {
        int c = atomic_load_explicit(&obj->curr, memory_order_acquire);
        if (c > obj->n) { return; }

        if (c % 3 != 0 && c % 5 != 0) {
            printNumber(c);
            atomic_store_explicit(&obj->curr, c + 1, memory_order_release);
        } else {
            sched_yield();
        }
    }
}

void fizzBuzzFree(FizzBuzz* obj) {
    free(obj);
}
#endif

// 法五：阻塞队列 / 消息传递
// 思路：用 4 个通道（每个通道 = mutex + coond + 一个令牌槽），令牌在
// 通道间流动。每个通道同一时刻只承载一个令牌，所以严格顺序自然成立
// 运行时间：6ms，击败60%

#include <pthread.h>

typedef struct {
    pthread_mutex_t mtx;
    pthread_cond_t cond;
    int has_token;
    int value;
} Channel;

static void ch_init(Channel *c) {
    pthread_mutex_init(&c->mtx, NULL);
    pthread_cond_init(&c->cond, NULL);
    c->has_token = 0;
    c->value = 0;
}

static void ch_destroy(Channel *c) {
    pthread_mutex_destroy(&c->mtx);
    pthread_cond_destroy(&c->cond);
}

static void ch_put(Channel *c, int v) {
    pthread_mutex_lock(&c->mtx);
    c->value = v;
    c->has_token = 1;
    pthread_cond_signal(&c->cond);
    pthread_mutex_unlock(&c->mtx);
}

static int ch_take(Channel *c) {
    pthread_mutex_lock(&c->mtx);
    while (!c->has_token) {
        pthread_cond_wait(&c->cond, &c->mtx);
    }
    int v = c->value;
    c->has_token = 0;
    pthread_mutex_unlock(&c->mtx);
    return v;
}

typedef struct {
    int n;
    Channel ch[4];
} FizzBuzz;

// 把结束令牌转发给其他 3 个通道，保证所有线程都能退出
static void broadcast_done(FizzBuzz *obj, int my_ch, int end_val) {
    for (int i = 0; i < 4; i++) {
        if (i != my_ch) ch_put(&obj->ch[i], end_val);
    }
}

static int next_ch(int v) {
    if (v % 15 == 0) return 2;
    if (v % 3 == 0) return 0;
    if (v % 5 == 0) return 1;
    return 3;
}

FizzBuzz* fizzBuzzCreate(int n) {
    FizzBuzz* obj = (FizzBuzz*) malloc(sizeof(FizzBuzz));
    obj->n = n;
    for (int i = 0; i < 4; i++) {
        ch_init(&obj->ch[i]);
    }
    ch_put(&obj->ch[3], 1);   // 从 number 线程处理 1 开始
    return obj;
}

// Don't change the following declarations
void printNumber(int a);
void printFizz();
void printBuzz();
void printFizzBuzz();

// printFizz() outputs "fizz".
void fizz(FizzBuzz* obj) {
    while (1) {
        int v = ch_take(&obj->ch[0]);
        if (v > obj->n) { broadcast_done(obj, 0, v); return; }
        printFizz();
        ch_put(&obj->ch[next_ch(v + 1)], v + 1);
    }
}

// printBuzz() outputs "buzz".
void buzz(FizzBuzz* obj) {
    while (1) {
        int v = ch_take(&obj->ch[1]);
        if (v > obj->n) { broadcast_done(obj, 1, v); return; }
        printBuzz();
        ch_put(&obj->ch[next_ch(v + 1)], v + 1);
    }
}

// printFizzBuzz() outputs "fizzbuzz".
void fizzbuzz(FizzBuzz* obj) {
    while (1) {
        int v = ch_take(&obj->ch[2]);
        if (v > obj->n) { broadcast_done(obj, 2, v); return; }
        printFizzBuzz();
        ch_put(&obj->ch[next_ch(v + 1)], v + 1);
    }
}

// You may call global function `void printNumber(int x)`
// to output "x", where x is an integer.
void number(FizzBuzz* obj) {
    while (1) {
        int v = ch_take(&obj->ch[3]);
        if (v > obj->n) { broadcast_done(obj, 3, v); return; }
        printNumber(v);
        ch_put(&obj->ch[next_ch(v + 1)], v + 1);
    }
}

void fizzBuzzFree(FizzBuzz* obj) {
    for (int i = 0; i < 4; i++) ch_destroy(&obj->ch[i]);
    free(obj);
}