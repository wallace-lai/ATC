
/**
 * 要求包装一个异步函数 fn，使其在超过 t 毫秒时自动拒绝
 * 并返回 "Time Limit Exceeded"。核心思想是
 * 让 fn 的执行与一个超时计时器进行“赛跑”，谁先完成就采用谁的结果
 */

/**
 * @param {Function} fn
 * @param {number} t
 * @return {Function}
 * 
 * 法一：Promise.race
 * 思路：Promise.race 接收一个 Promise 数组，返回最先
 * 完成（resolve 或 reject）的那个 Promise 的结果。
 * 只需将 fn(...args) 与一个在 t 毫秒后 reject 的定时器 
 * Promise 一起传入即可。
 */
var timeLimit = function(fn, t) {
    return async function(...args) {
        return Promise.race([
            fn(...args), // fn 是 async 函数，调用后自动返回 Promise
            new Promise((_, reject) =>
                setTimeout(() => reject('Time Limit Exceeded'), t)
            )
        ]);
    };
};

/**
 * @param {Function} fn
 * @param {number} t
 * @return {Function}
 * 
 * 法二：手动 new Promise + setTimeout
 * 思路：不使用 Promise.race，而是手动构造一个 Promise，
 * 在其中同时启动超时计时器并监听 fn 的结果。利用 Promise 状态
 * 只能改变一次 的特性，谁先触发谁生效
 */
var timeLimit = function(fn, t) {
    return async function(...args) {
        return new Promise((resolve, reject) => {
            // 启动超时计时器
            setTimeout(() => reject('Time Limit Exceeded'), t);
            // 监听 fn 的执行结果
            fn(...args)
                .then(resolve)
                .catch(reject);
        });
    };
};

/**
 * @param {Function} fn
 * @param {number} t
 * @return {Function}
 * 
 * 法三：手动定时器 + 清理（避免内存泄漏，工程实践推荐）
 * 思路：思路一和思路二都有一个潜在问题：即使 fn 在时限内成功完成，
 * 超时计时器仍然会继续运行，直到 t 毫秒后才触发（尽管其结果被忽略）。
 * 在长时间运行或高频调用的场景中，这会造成不必要的定时器堆积。
 */
var timeLimit = function(fn, t) {
    return async function(...args) {
        return new Promise((resolve, reject) => {
            const timer = setTimeout(() => {
                reject('Time Limit Exceeded');
            }, t);

            fn(...args)
                .then((result) => {
                    clearTimeout(timer); // 成功时清理定时器
                    resolve(result);
                })
                .catch((err) => {
                    clearTimeout(timer); // 失败时也清理
                    reject(err);
                });
        });
    };
};