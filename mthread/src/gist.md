# 线程同步

线程同步机制总结如下：

| 同步机制                        | 核心原理                                                     | 等待/阻塞方式                                         | 并发度与所有权                                        | 主要性能开销                                    | 主要优势                                       | 局限与注意事项                                               | 典型 C 接口                                                  | 典型场景                                    |
| :------------------------------ | :----------------------------------------------------------- | :---------------------------------------------------- | :---------------------------------------------------- | :---------------------------------------------- | :--------------------------------------------- | :----------------------------------------------------------- | :----------------------------------------------------------- | :------------------------------------------ |
| **互斥锁 Mutex**                | 通过加锁/解锁保证同一时刻只有一个线程进入临界区              | 获取失败时通常**睡眠阻塞**，锁释放后被唤醒            | 同一时刻仅 **1 个**线程持有；有明确持有者             | 竞争激烈时有**上下文切换**和内核/用户态切换开销 | 简单通用；等待时不浪费 CPU；适合保护较长临界区 | 临界区极短时切换开销可能不划算；需防死锁、重复加锁           | `pthread_mutex_t`：`pthread_mutex_lock/unlock`               | 保护共享变量、链表、计数器等任意临界区      |
| **自旋锁 Spinlock**             | 获取失败时线程**忙等待**，循环检查锁是否可用                 | **不睡眠**，持续占用 CPU 自旋                         | 同一时刻仅 **1 个**线程持有；有持有者                 | 无上下文切换，但等待时**浪费 CPU**              | 多核上锁持有时间极短时响应快、开销低           | 单核通常不适用；锁持有时间长会严重浪费 CPU；可能优先级反转   | `pthread_spinlock_t`：`pthread_spin_lock/unlock`             | 多核环境下极短临界区，如简单标志位保护      |
| **信号量 Semaphore**            | 维护一个计数，`P/wait` 申请资源减 1，`V/post` 释放资源加 1；计数为 0 时等待 | 计数不足时**阻塞睡眠**，`post` 后唤醒                 | 计数可 **>1**，允许多个线程同时访问；**无所有权概念** | 阻塞/唤醒有调度开销；计数操作需原子保证         | 可限制并发数量；可用于线程间通知和顺序控制     | 使用不当易出错；无持有者概念，一个线程可 `post` 另一个线程等待的信号量 | `sem_t`：`sem_wait/sem_post`                                 | 资源池限流、生产者-消费者计数、按序执行通知 |
| **条件变量 Condition Variable** | 线程在条件不满足时等待；另一线程修改条件后发出通知           | `wait` 时**原子释放互斥锁并睡眠**，被唤醒后重新获取锁 | 本身不提供互斥；条件由共享状态决定                    | 等待时基本不耗 CPU；唤醒涉及调度开销            | 高效等待复杂条件变化；适合事件通知             | 必须用 `while` 循环检查条件，防**虚假唤醒**；通知前需正确加锁 | `pthread_cond_t` + `pthread_mutex_t`：`pthread_cond_wait/signal/broadcast` | 生产者-消费者模型、复杂状态等待             |
| **读写锁 Read-Write Lock**      | 区分读锁和写锁：读锁共享，写锁独占                           | 读锁可并发；写锁冲突时阻塞等待                        | 多读并发，或 **1 个写者独占**；读/写有持有状态        | 状态维护比互斥锁复杂；写频繁时可能不如互斥锁    | 读多写少场景可显著提高读并发                   | 实现可能有读者优先/写者优先差异；写饥饿风险需注意            | `pthread_rwlock_t`：`rdlock/wrlock/unlock`                   | 缓存、配置表等读多写少共享数据              |
| **原子操作 Atomic**             | 依赖 CPU 原子指令或 CAS，保证单个操作不可分割                | **无锁、不阻塞**                                      | 针对单个原子变量；无传统锁所有权                      | 通常极低；高竞争下 CAS 可能反复重试             | 无锁、性能高；适合简单计数和标志位             | 只适合单变量简单操作，不能保护复杂临界区；需注意内存序       | C11 `stdatomic.h`：`atomic_int`、`atomic_fetch_add` 等       | 计数器、状态标志、无锁数据结构基础          |
| **屏障 Barrier**                | 一组线程在屏障点相互等待，全部到达后一起继续                 | 先到线程**阻塞等待**，最后一个到达后集体释放          | 协调一组线程；无资源所有权                            | 涉及集体等待和唤醒；线程数多时协调开销增加      | 实现阶段性集体同步，逻辑清晰                   | 只适合“所有线程到齐再继续”的场景；需固定线程组               | `pthread_barrier_t`：`pthread_barrier_wait`                  | 分阶段并行计算、每阶段结束统一同步          |

## POSIX 接口

### 互斥锁

（1）创建与销毁

```c
#include <pthread.h>

int pthread_mutex_init(pthread_mutex_t *restrict mutex,
    const pthread_mutexattr_t *restrict attr);

pthread_mutex_t mutex = PTHREAD_MUTEX_INITIALIZER;

int pthread_mutex_destroy(pthread_mutex_t *mutex);
```

（2）加锁和解锁

```c
int pthread_mutex_lock(pthread_mutex_t *mutex);
int pthread_mutex_trylock(pthread_mutex_t *mutex);
int pthread_mutex_unlock(pthread_mutex_t *mutex);
```

### 自旋锁

（1）创建与销毁

```c
#include <pthread.h>

int pthread_spin_init(pthread_spinlock_t *lock, int pshared);
int pthread_spin_destroy(pthread_spinlock_t *lock);
```

（2）加锁和解锁

```c
int pthread_spin_lock(pthread_spinlock_t *lock);
int pthread_spin_trylock(pthread_spinlock_t *lock);
int pthread_spin_unlock(pthread_spinlock_t *lock);
```

### 读写锁

（1）创建与销毁

```c
#include <pthread.h>

int pthread_rwlock_init(pthread_rwlock_t *restrict rwlock,
    const pthread_rwlockattr_t *restrict attr);
pthread_rwlock_t rwlock = PTHREAD_RWLOCK_INITIALIZER;

int pthread_rwlock_destroy(pthread_rwlock_t *rwlock);
```

（2）加锁与解锁

```c
int pthread_rwlock_rdlock(pthread_rwlock_t *rwlock);
int pthread_rwlock_tryrdlock(pthread_rwlock_t *rwlock);

int pthread_rwlock_wrlock(pthread_rwlock_t *rwlock);
int pthread_rwlock_trywrlock(pthread_rwlock_t *rwlock);

int pthread_rwlock_unlock(pthread_rwlock_t *rwlock);
```

### 信号量

（1）创建与销毁

```c
#include <semaphore.h>

int sem_init(sem_t *sem, int pshared, unsigned int value);
int sem_destroy(sem_t *sem);
```

（2）P 操作

```c
int sem_wait(sem_t *sem);
int sem_trywait(sem_t *sem);
int sem_timedwait(sem_t *restrict sem,
    const struct timespec *restrict abs_timeout);
```

（3）V 操作

```c
int sem_post(sem_t *sem);
```

### 条件变量

（1）创建与销毁

```c
#include <pthread.h>

int pthread_cond_init(pthread_cond_t *restrict cond,
    const pthread_condattr_t *restrict attr);
pthread_cond_t cond = PTHREAD_COND_INITIALIZER;

int pthread_cond_destroy(pthread_cond_t *cond);
```

（2）阻塞

```c
int pthread_cond_wait(pthread_cond_t *restrict cond,
    pthread_mutex_t *restrict mutex);

int pthread_cond_timedwait(pthread_cond_t *restrict cond,
    pthread_mutex_t *restrict mutex,
    const struct timespec *restrict abstime);
```

（3）唤醒

```c
int pthread_cond_broadcast(pthread_cond_t *cond);
int pthread_cond_signal(pthread_cond_t *cond);
```

### 原子操作

（1）初始化

```c
#include <stdatomic.h>

void atomic_init( volatile A* obj, C desired );
```

（2）算术与逻辑运算

```c
atomic_fetch_add
atomic_fetch_add_explicit

atomic_fetch_sub
atomic_fetch_sub_explicit

atomic_fetch_and
atomic_fetch_and_explicit

atomic_fetch_or
atomic_fetch_or_explicit

atomic_fetch_xor
atomic_fetch_xor_explicit
```

（3）读取与交换

```c
atomic_store
atomic_store_explicit

atomic_load
atomic_load_explicit

atomic_exchange
atomic_exchange_explicit
```

（4）CAS原语

```c
atomic_compare_exchange_strong
atomic_compare_exchange_strong_explicit

atomic_compare_exchange_weak
atomic_compare_exchange_weak_explicit
```

（5）内存序

- memory_order_relaxed
- memory_order_consume
- memory_order_acquire
- memory_order_release
- memory_order_acq_rel
- memory_order_seq_cst


### 屏障

**`pthread` 屏障和内存序的关系：**屏障是一个强制的、粗粒度的内存同步原语。它不接收内存序参数，但其 POSIX 规范定义的语义，在实现上正是通过 acquire/release 内存序来达成的，从而在所有参与线程间建立起可靠的 happens-before 关系，保证屏障之前的内存操作对之后的所有线程可见。

（1）创建

```c
int pthread_barrier_init(pthread_barrier_t *restrict barrier,
    const pthread_barrierattr_t *restrict attr,
    unsigned count);
```

- 创建一个屏障对象，并指定参与同步的线程数量 `count`；
- 只有当 count 个线程都调用了 `pthread_barrier_wait` 后，所有线程才会被同时放行；

（2）销毁

```c
int pthread_barrier_destroy(pthread_barrier_t *barrier);
```
- 释放屏障占用的资源；
- 前提是没有任何线程正阻塞在该屏障上，否则行为未定义；
- 销毁后，屏障对象可以被重新 `init` 复用；

（2）在屏障上等待

```c
int pthread_barrier_wait(pthread_barrier_t *barrier);
```

- 调用此函数的线程会阻塞，直到等待的线程数达到初始化时指定的 `count`；
- 此时，所有等待的线程会同时被唤醒并继续执行；

这个函数的返回值有一个特殊设计：

- 对于每一批被同步的 count 个线程，有且仅有一个线程会收到特殊返回值 PTHREAD_BARRIER_SERIAL_THREAD。

- 其余所有线程的返回值为 0。

这个机制通常用于让某个线程（收到特殊值的那个）在屏障后执行一次性的“串行”工作（如汇总结果），而其他线程继续并行。具体哪个线程收到该值是不确定的。

---

# C11/POSIX 六种内存序详解

## 🧠 背景：为什么需要内存序

在理解内存序之前，必须先明白一个问题：**编译器和 CPU 都会对内存访问指令进行重排**。

- **编译器**为了优化，可能改变指令顺序。
- **CPU** 通过乱序执行、Store Buffer、缓存一致性协议等机制，使得一个线程的写操作以不同于程序顺序的方式被另一个线程观察到。

在单线程中这没有问题（as-if 规则保证结果一致），但在多线程中，如果没有约束，一个线程写入的数据可能以"错误"的顺序被另一个线程看到，导致数据竞争和逻辑错误。

**内存序（memory order）就是用来约束这种重排的**，它告诉编译器和 CPU：哪些重排是允许的，哪些必须禁止。

C11 标准定义了六种内存序，从最宽松到最严格依次是：

```
relaxed < consume < acquire < seq_cst   （读侧）
relaxed < release < seq_cst             （写侧）
acq_rel = acquire + release             （读-改-写）
```

---

## 1️⃣ `memory_order_relaxed`：最宽松

**语义**：只保证**原子性**和**该原子变量自身的修改顺序一致性**（modification order）。不提供任何跨线程的同步或顺序保证。

- 该原子操作本身是不可分割的。
- 所有线程对该变量的修改会形成一个全局一致的顺序（不会出现两个线程看到不同的修改顺序）。
- **但**：它前后的普通读写可以被任意重排到它之前或之后。

**典型用途**：单纯计数、统计，不需要用这个值去同步其他数据。

```c
// 引用计数增加，不需要任何顺序保证
atomic_fetch_add_explicit(&refcount, 1, memory_order_relaxed);
```

---

## 2️⃣ `memory_order_consume`：依赖排序（已不推荐）

**语义**：只对**数据依赖**的操作施加顺序约束。它保证：在该 consume 操作**之后**、且**依赖于该操作返回值**的读写，不会被重排到它之前。对没有数据依赖的操作，则不做约束。

**现状**：这是设计上最微妙、实现上最困难的一种内存序。由于编译器很难精确追踪"数据依赖"，几乎所有实现都直接将其**等同于 `memory_order_acquire`**。C++17 曾建议废弃，**C++20 正式将其标记为不推荐使用（deprecated）**，建议直接用 `acquire` 替代。POSIX 对齐 C 标准，因此也继承了这一状态。

**结论**：**实际编程中不要使用它，用 `acquire` 代替。**

---

## 3️⃣ `memory_order_acquire`：获取（用于读）

**语义**：用于 **load** 操作。保证在该 acquire 操作**之后**的所有读写操作，**不会被重排到该操作之前**。

它就像一个"向下单向闸门"：闸门之后的操作不能跑到闸门之前。

**核心作用**：与 `release` 配对，建立 **synchronizes-with**（同步于）关系。

```
线程 A:  store(data)  →  store(flag, release)
线程 B:  load(flag, acquire)  →  load(data)
```

如果 B 的 acquire load 读到了 A 的 release store 所写的值，那么 A 在 release 之前的**所有写入**（包括 `data`）对 B 在 acquire 之后的**所有读取**都是可见的。这就是经典的**发布-订阅（publish-subscribe）**模式。

---

## 4️⃣ `memory_order_release`：释放（用于写）

**语义**：用于 **store** 操作。保证在该 release 操作**之前**的所有读写操作，**不会被重排到该操作之后**。

它就像一个"向上单向闸门"：闸门之前的操作不能跑到闸门之后。

与 `acquire` 配合，确保"发布"操作之前的所有数据修改，在对端"获取"之后都可见。

---

## 5️⃣ `memory_order_acq_rel`：获取-释放（用于读-改-写）

**语义**：同时具备 `acquire` 和 `release` 的语义。用于**读-改-写（RMW）**操作，如 `atomic_fetch_add`、`atomic_compare_exchange`、`atomic_exchange` 等。

- 作为"读"（看到旧值）时，有 acquire 语义；
- 作为"写"（写入新值）时，有 release 语义。

**典型场景**：自旋锁的 `compare_exchange`、无锁队列中的节点交换、引用计数的"最后一个释放者"判断。

```c
// 自旋锁加锁
while (!atomic_exchange_explicit(&lock, 1, memory_order_acq_rel)) { /* spin */ }
```

---

## 6️⃣ `memory_order_seq_cst`：顺序一致性（最严格）

**语义**：最强的一致性保证。除了具备 acquire/release 的全部语义外，还额外保证：**所有 `seq_cst` 操作在所有线程之间形成一个单一的全局全序（total order）**，每个线程看到的这些操作的先后顺序都是一致的。

这是 C11 的**默认内存序**（所有不带 `_explicit` 的原子操作都隐含使用它）。它最容易推理，但性能开销也最大（在弱内存模型架构如 ARM/PowerPC 上可能需要内存屏障指令）。

**典型场景**：Dekker 算法、Peterson 算法、需要全局一致顺序的复杂同步协议。

---

## 📊 强弱关系与归类

| 内存序 | 适用操作 | 关键保证 | 与 Pthreads 的类比 |
|---|---|---|---|
| `relaxed` | load/store/RMW | 仅原子性与修改顺序 | 无 |
| `consume` | load | 仅依赖排序（已弃用） | ≈ acquire |
| `acquire` | load | 之后的读不能前移 | `pthread_mutex_lock` |
| `release` | store | 之前的读不能后移 | `pthread_mutex_unlock` |
| `acq_rel` | RMW | acquire + release | lock 与 unlock 合一 |
| `seq_cst` | 全部 | 全局单一全序 | 最强的 mutex 语义 |

**包含关系**：

- `seq_cst` ⊃ `acquire` ⊃ `consume` ⊃ `relaxed`（读侧）
- `seq_cst` ⊃ `release` ⊃ `relaxed`（写侧）
- `acq_rel` = `acquire` ∪ `release`

---

## 🎯 实践中的选择建议

1. **默认用 `seq_cst`**：除非有明确的性能需求，否则它最不容易出错。
2. **发布-订阅用 `release`/`acquire`**：这是最常见的高性能模式（如初始化数据后发布指针）。
3. **纯计数用 `relaxed`**：引用计数、统计计数器不需要顺序保证。
4. **RMW 操作用 `acq_rel`**：如自旋锁、无锁数据结构中的 CAS。
5. **永远不要用 `consume`**：已被标准弃用，用 `acquire` 替代。

### 💡 一个经典的心智模型

把 `acquire` 想成"**读闸门向下开**"（后面的操作不能跑到前面），把 `release` 想成"**写闸门向上开**"（前面的操作不能跑到后面）。两者配对时，release 之前的所有写入，都会被 acquire 之后的所有读取所看到——这就是**happens-before** 关系的建立方式，也是所有无锁同步正确性的根基。

---

## Rust 同步机制接口

以下是 Rust 中主要同步机制的接口对照。Rust 的标准库提供了核心的同步原语，而一些更专门的机制（如自旋锁、信号量）则通常依赖 `parking_lot`、`spin`、`crossbeam` 等成熟的第三方 crate。

### 🔒 互斥锁 (Mutex)

用于保护共享数据，确保同一时间只有一个线程能访问。

**标准库 `std::sync::Mutex<T>`**
这是最基础的互斥锁，具有“中毒”（Poisoning）机制。

*   **创建**：`Mutex::new(value)`。
*   **获取锁**：`lock()` 会阻塞当前线程直到获得锁，返回一个 `Result<MutexGuard<T>, PoisonError>`。`try_lock()` 则会立即返回，如果锁不可用则返回 `Err`。
*   **访问数据**：通过返回的 RAII 守卫 `MutexGuard` 来访问内部数据，解引用即可。当守卫离开作用域时，锁会自动释放。
*   **中毒处理**：如果线程在持有锁时 panic，互斥锁会“中毒”。后续的 `lock()` 或 `try_lock()` 调用会返回 `Err(PoisonError)`，可以通过 `into_inner()` 获取到守卫并忽略中毒状态。

**第三方库 `parking_lot::Mutex<T>`**
通常在性能上优于标准库，且接口更简洁，**不支持中毒机制**，`lock()` 直接返回 `MutexGuard` 而非 `Result`。

### 🔄 自旋锁 (SpinLock)

线程在获取锁失败时不会休眠，而是忙等待（自旋），适用于锁持有时间极短的场景。

**第三方库 `spin::Mutex<T>`**
`spin` crate 提供了基于自旋的同步原语。

*   **接口**：与标准库 `Mutex` 类似，使用 `spin::Mutex::new(value)` 创建，并通过 `lock()` 方法获取一个自旋守卫。
*   **手写实现**：也可以利用 `AtomicBool` 和 `UnsafeCell<T>` 手动实现一个简单的自旋锁。其核心逻辑是在循环中通过 `compare_exchange` 尝试将状态从 `false` 原子地设为 `true`（表示锁定）。

### 📖 读写锁 (RwLock)

允许多个读者同时访问，或者一个写者独占访问。

**标准库 `std::sync::RwLock<T>`**
*   **获取读锁**：`read()`，返回 `RwLockReadGuard`，允许多个线程同时持有。
*   **获取写锁**：`write()`，返回 `RwLockWriteGuard`，保证独占访问。
*   **中毒**：与 `Mutex` 类似，`RwLock` 在写锁被 panic 打断时会中毒；但读锁期间的 panic 不会导致中毒。

**第三方库 `parking_lot::RwLock<T>`**
同样地，提供了比标准库更高效的实现，并且没有中毒机制，接口更直接。

### 🚦 信号量 (Semaphore)

一个计数器，用于控制同时访问某个资源的线程数量。

Rust **标准库并未直接提供信号量**，需要使用第三方 crate。

**第三方库 `async_lock::Semaphore`** (异步)
适用于异步上下文。
*   **创建**：`Semaphore::new(n)` 创建一个允许 `n` 个并发的信号量。
*   **获取许可**：`acquire().await` 异步地获取一个许可（返回 `SemaphoreGuard`）。`try_acquire()` 则会立即尝试，返回 `Option<SemaphoreGuard>`。

**第三方库 `crossbeam`** (同步)
`crossbeam` 提供了同步版本的信号量，其 API 通常包含 `acquire`（等待并获取许可）和 `release`/`signal`（释放许可）等方法。

**其他**：`tokio::sync::Semaphore` 是异步生态中另一个非常常用的选择。

### ⏳ 条件变量 (Condvar)

允许线程在某个条件不满足时阻塞，并在条件可能满足时被其他线程唤醒。

**标准库 `std::sync::Condvar`**
条件变量总是与一个 `Mutex` 配合使用。

*   **创建**：`Condvar::new()`。
*   **等待**：`wait(guard)` 会原子地释放关联的互斥锁并阻塞当前线程。当被唤醒时，它会重新获取锁并返回新的守卫。`wait_while(guard, condition)` 是更安全的封装，它会循环等待直到条件为真，以避免虚假唤醒。
*   **通知**：`notify_one()` 唤醒一个等待的线程；`notify_all()` 唤醒所有等待的线程。

### ⚛️ 原子操作 (Atomic)

提供底层的、无锁的共享内存通信原语。

**标准库 `std::sync::atomic`**
该模块为多种基础类型提供了原子版本，如 `AtomicBool`、`AtomicIsize`、`AtomicUsize`、`AtomicPtr` 等。

*   **核心方法**：`load(order)` 原子地读取值；`store(val, order)` 原子地写入值；`compare_exchange(current, new, success_order, failure_order)` 是构建无锁数据结构的关键 CAS 操作。还有 `fetch_add`、`fetch_sub` 等原子算术方法。
*   **内存顺序 (`Ordering`)**：每个原子操作都需要一个 `Ordering` 参数来指定内存屏障的强度，可选值包括 `Relaxed`、`Acquire`、`Release`、`AcqRel` 和 `SeqCst`。

### 🚧 屏障 (Barrier)

让多个线程在某个点上同步，直到所有线程都到达该点后才能继续。

**标准库 `std::sync::Barrier`**
*   **创建**：`Barrier::new(n)` 创建一个可以阻塞 `n` 个线程的屏障。
*   **等待**：`wait()` 方法会阻塞当前线程，直到第 `n` 个线程调用 `wait()`。此时，所有线程会被同时唤醒，屏障也可以被重用。`wait()` 返回一个 `BarrierWaitResult`，可以通过 `is_leader()` 判断当前线程是否是“领导者”（即最后一个到达的线程）。

### 💎 总结

Rust 的同步策略倾向于将**核心原语**放在标准库中，而将**更专门或高性能**的实现交给第三方 crate 生态。

*   **标准库覆盖**：`Mutex`、`RwLock`、`Condvar`、原子操作和 `Barrier` 都可以在 `std::sync` 中直接使用，无需额外依赖。
*   **生态补充**：自旋锁（`spin`）和信号量（`async_lock`, `crossbeam`, `tokio`）则需要引入相应的 crate。`parking_lot` 则作为高性能的锁实现，常被用作标准库锁的替代品。


## Rust同步接口

### 互斥锁 `Mutex`

（1）创建

```rust
use std::sync::Mutex;

// 创建一个保护 i32 数据的互斥锁
let m = Mutex::new(5);
```

（2）加锁（阻塞式）

```rust
use std::sync::Mutex;

let m = Mutex::new(5);
{
    // 获取锁，num 是 MutexGuard<i32> 类型
    let mut num = m.lock().unwrap();
    // 通过 DerefMut 修改内部数据
    *num = 6;
    // num 离开作用域，锁自动释放
}
// Mutex { data: 6, poisoned: false, ...}
println!("m = {:?}", m);
```

（3）加锁（非阻塞式）

```rust
use std::thread;

use std::sync::Arc;
use std::sync::Mutex;

let lock1 = Arc::new(Mutex::new(0));
let lock2 = Arc::clone(&lock1);

let _ = thread::spawn(move || {
    let mut guard = lock2.lock().unwrap();
    *guard = 10;
}).join();

// try_lock：拿不到就立刻返回，不等待
match lock1.try_lock() {
    Ok(mut guard) => println!("The value is {:?}", *guard),
    Err(e) => println!("The error is {:?}", e),
}
```

`try_lock`适合不愿意等待的场景，例如后台周期性任务尝试拿锁，拿不到就跳过本轮；或者用于实现带超时的锁获取逻辑（配合外部计时）。

（4）多线程共享 Mutex 所有权

```rust
use std::thread;

use std::sync::{
    Arc,
    Mutex,
};

fn main() {
    let counter = Arc::new(Mutex::new(0u64));
    let mut handles = vec![];

    for _ in 0..20 {
        let cnt = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            // 使用 unwrap 意味着如何发生了中毒，程序直接 panic
            let mut num = cnt.lock().unwrap();
            *num += 1;
        }));
    }

    for h in handles {
        h.join().unwrap();
    }

    // 答案必定是 20
    println!("Counter result is {:?}", *counter.lock().unwrap());
}
```

### 读写锁 `RwLock`

（1）创建

```rust
use std::sync::RwLock;

// 保护一个 i32 数据
let lock = RwLock::new(5);
```

实践中，`RwLock` 几乎总是和 `Arc` 配合，以实现跨线程共享：

```rust
let data = Arc::new(RwLock::new(5));
```

（2）`read` 获取共享读锁

```rust
let lock = RwLock::new(5);

let r1 = lock.read().unwrap();
let r2 = lock.read().unwrap();
assert_eq!(*r1, 5);
assert_eq!(*r2, 5);
```

（3）`write` 获取独占写锁

```rust
let lock = RwLock::new(5);

let mut w = lock.write().unwrap();
*w += 1;
assert_eq!(*w, 6);

// w 离开作用域，写锁释放
```

（4）原子锁降级

`downgrade` 消费写守卫，原子地将独占锁转换为共享锁，期间不允许任何写者插入。

```rust
use std::sync::{Arc, RwLock, RwLockWriteGuard};
use std::thread;

let rw = Arc::new(RwLock::new(1));

let mut write_guard = rw.write().unwrap();

let rw_clone = Arc::clone(&rw);
let writer_thread = thread::spawn(move || {
    // 这个写者会一直阻塞，直到主线程的读守卫释放
    let mut w = rw_clone.write().unwrap();
    *w = 3;
});

*write_guard = 2;

// 原子降级：在降级完成之前，写者线程不可能插入
let read_guard = RwLockWriteGuard::downgrade(write_guard);
assert_eq!(*read_guard, 2, "降级是原子的，数据不可能被写者改动");
// 读守卫释放后，上面的写者线程才能继续
drop(read_guard);
writer_thread.join().unwrap();
```

### 条件变量 `Condvar`

（1）创建

```rust
use std::sync::Condvar;

let cond = Condvar::new();
```

实践中，通常把它和 Mutex 放在同一个 Arc 元组里共享：

```rust
use std::sync::{
    Arc,
    Mutex,
    Condvar,
};

let pair = Arc::new((
    Mutex::new(false),
    Condvar::new()
));
```

（2）`wait` 和 `notify`

```rust
use std::thread;

use std::sync::{
    Arc,
    Mutex,
    Condvar,
};

fn main() {
    let p1 = Arc::new((
        Mutex::new(false),
        Condvar::new()
    ));
    let p2 = Arc::clone(&p1);

    thread::spawn(move || {
        let (lock, cond) = &*p2;
        let mut started = lock.lock().unwrap();
        println!("Thread starter triggered.");
        *started = true;
        cond.notify_one();
    });

    let (lock, cond) = &*p1;
    let mut started = lock.lock().unwrap();
    while !*started {
        started = cond.wait(started).unwrap();
    }
    println!("Thread worker triggered.");
}
```

（3）`wait-while`：把循环检查谓词

上述案例中的手写循环可以使用 `wait-while` 代替：

```rust
// let mut started = lock.lock().unwrap();
// while !*started {
//     started = cond.wait(started).unwrap();
// }

let guard = cond.wait_while(lock.lock().unwrap(), |started| !*started).unwrap();
```

闭包返回 `true` 就继续等待；返回 `false` 时返回持有的 `MutexGuard`。

### 原子操作

`std::sync::atomic` 提供了与原生整数类型对应的原子包装器。比如：`AtomicBool`、`AtomicI8/I16/I32/I64`等等。

（1）原子读写

```rust
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};

let flag = AtomicBool::new(false);

flag.store(true, Ordering::Release);    // 原子写入
let v = flag.load(Ordering::Acquire);   // 原子读取
assert!(v);
```

- `store` 可用的 `Ordering`是：
  - Relaxed
  - Release
  - SeqCst
- `load` 可用的 `Ordering`是：
  - Relaxed
  - Acquire
  - SeqCst

（2）原子读-改-写

以下的 `fetch_*` 系列都是**原子地**完成“读旧值 → 计算新值 → 写回”并返回旧值的操作：

- fetch_add
- fetch_sub
- fetch_and
- fetch_or
- fetch_xor
- swap

下面是一个完整的无锁多线程计数器案例：

```rust
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

fn main() {
    let counter = Arc::new(AtomicUsize::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        let c = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..1000 {
                c.fetch_add(1, Ordering::Relaxed);
            }
        }));
    }

    for h in handles {
        h.join().unwrap();
    }
    assert_eq!(counter.load(Ordering::Relaxed), 10_000);
}
```

这里使用 Relaxed 的原因是：这个计数器只关心最终的总数，不用它来同步任何其他数据。fetch_add 本身的原子性已经保证了每次加一不会丢失，而 Relaxed 不做额外的内存顺序约束，是纯计数场景下最快的选择。

（3）CAS操作

`fetch_*` 能做的只是“对单个变量做固定运算”。当你需要“只有当变量仍然是我预期的值时，才把它改成新值”，就要用 `compare_exchange`。它接收四个参数：`current`（预期旧值）、`new`（新值）、`success`（成功时的内存顺序）、`failure`（失败时的内存顺序），返回 `Result<旧值, 实际值>`。

```rust
use std::sync::atomic::{AtomicUsize, Ordering};

let value = AtomicUsize::new(5);

// 只有当前值确实是 5 时才改为 10
match value.compare_exchange(5, 10, Ordering::AcqRel, Ordering::Acquire) {
    Ok(old) => println!("成功，旧值 {old}"),
    Err(actual) => println!("失败，实际值是 {actual}"),
}
```

`compare_exchange_weak` 与 `compare_exchange` 的语义相同，但允许虚假失败（spurious failure）：即使当前值确实等于 `current`，它也可能返回 `Err`，原因可能是架构限制或实现细节。因此 `weak` 版本必须放在循环中使用

```rust
use std::sync::atomic::{AtomicUsize, Ordering};

fn increment_if_less_than(atom: &AtomicUsize, limit: usize) -> bool {
    let mut current = atom.load(Ordering::Relaxed);
    loop {
        if current >= limit {
            return false;
        }
        match atom.compare_exchange_weak(
            current,
            current + 1,
            Ordering::AcqRel,   // 成功：读-改-写，需要 Acquire + Release
            Ordering::Acquire,  // 失败：只是一次 load，Acquire 足够
        ) {
            Ok(_) => return true,
            Err(actual) => current = actual,  // 被人改了，拿到最新值重试
        }
    }
}
```

（4）把 CAS 循环封装成函数

手写 CAS 循环容易出错。`fetch_update` 接受一个闭包，闭包接收当前值并返回 `Some(new_value)` 表示要更新，或返回 `None` 表示不更新。它内部自动完成 CAS 重试循环，返回 `Result<旧值, 最终值>`。

```rust
use std::sync::atomic::{AtomicUsize, Ordering};

let atom = AtomicUsize::new(10);

// 只有值小于 20 时才加 5，否则不改
let result = atom.fetch_update(Ordering::AcqRel, Ordering::Acquire, |v| {
    if v < 20 { Some(v + 5) } else { None }
});
```

### 屏障

（1）创建

```rust
use std::sync::{
    Arc,
    Barrier,
};

// 创建一个 4 个线程的屏障
let barrier = Arc::new(Barrier::new(4));
```

（2）等待并到达

```rust
fn main() {
    let n = 4;
    let barrier = Arc::new(Barrier::new(n));
    let mut handles = vec![];

    for i in 1..n {
        let b = Arc::clone(&barrier);
        handles.push(thread::spawn(|| {
            println!("线程 {i} 到达屏障");
            b.wait();   // 前 3 个线程在此阻塞
            println!("线程 {i} 通过屏障");
        }));
    }

    for h in handles {
        h.join().unwrap();
    }
}
```


