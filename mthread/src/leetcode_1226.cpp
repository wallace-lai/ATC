#if 0
// LeetCode 判定答案错误
// 法一：服务生解法
#include <mutex>
#include <semaphore>
#include <functional>

using namespace std;

class DiningPhilosophers {
private:
    mutex forks[5];
    counting_semaphore<4> waiter{4};

public:
    DiningPhilosophers() = default;

    void wantsToEat(int i,
        function<void()> pickLeftFork,
        function<void()> pickRightFork,
        function<void()> eat,
        function<void()> putLeftFork,
        function<void()> putRightFork) {
		int lf = i;
        int rf = (i + 1) % 5;

        waiter.acquire();

        forks[lf].lock();
        pickLeftFork();
        forks[rf].lock();
        pickRightFork();

        eat();

        putLeftFork();
        forks[lf].unlock();
        putRightFork();
        forks[rf].unlock();

        waiter.release();
    }
};
#endif

#if 0
// LeetCode 判定答案错误
// 法二：奇偶编号策略
#include <mutex>
#include <functional>

using namespace std;

class DiningPhilosophers {
private:
    mutex forks[5];

public:
    DiningPhilosophers() = default;

    void wantsToEat(int i,
        function<void()> pickLeftFork,
        function<void()> pickRightFork,
        function<void()> eat,
        function<void()> putLeftFork,
        function<void()> putRightFork) {
		int lf = i;
        int rf = (i + 1) % 5;

        if (i % 2 == 0) {
            forks[lf].lock();
            pickLeftFork();
            forks[rf].lock();
            pickRightFork();
        } else {
            forks[rf].lock();
            pickRightFork();
            forks[lf].lock();
            pickLeftFork();
        }

        eat();

        putLeftFork();
        forks[lf].unlock();
        putRightFork();
        forks[rf].unlock();
    }
};
#endif

#if 0
// LeetCode 判定答案错误
// 法三：原子性获取（同时拿起两把叉子）
#include <mutex>
#include <functional>

using namespace std;

class DiningPhilosophers {
private:
    mutex forks[5];
    mutex pickup_mtx;

public:
    DiningPhilosophers() = default;

    void wantsToEat(int i,
        function<void()> pickLeftFork,
        function<void()> pickRightFork,
        function<void()> eat,
        function<void()> putLeftFork,
        function<void()> putRightFork) {
		int lf = i;
        int rf = (i + 1) % 5;

        pickup_mtx.lock();

        forks[lf].lock();
        pickLeftFork();
        forks[rf].lock();
        pickRightFork();

        pickup_mtx.unlock();

        eat();

        putLeftFork();
        forks[lf].unlock();
        putRightFork();
        forks[rf].unlock();
    }
};
#endif

// 法四：原子性获取
#include <mutex>
#include <functional>

using namespace std;

class DiningPhilosophers {
    mutex forks[5];

public:
    DiningPhilosophers() = default;

    void wantsToEat(int i,
        function<void()> pickLeftFork,
        function<void()> pickRightFork,
        function<void()> eat,
        function<void()> putLeftFork,
        function<void()> putRightFork) {
		int left = i;
        int right = (i + 1) % 5;

        int first = min(left, right);
        int second = max(left, right);

        forks[first].lock();
        forks[second].lock();

        pickLeftFork();
        pickRightFork();
        eat();
        putLeftFork();
        putRightFork();

        forks[second].unlock();
        forks[first].unlock();
    }
};