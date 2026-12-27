
/**
 * 要求在不使用内置 Promise.all 的情况下，手动实现其核心功能。
 * 解题的关键在于并行启动所有异步任务，并按原始顺序收集结果，
 * 同时处理好首个拒绝的情况。
 */

/**
 * @param {Array<Function>} functions
 * @return {Promise<any>}
 */
var promiseAll = function(functions) {
    return new Promise((resolve, reject) => {
        const results = new Array(functions.length);
        let resolveCount = 0;

        // 边界情况：空数组直接解析
        if (functions.length === 0) {
            resolve([]);
            return;
        }

        functions.forEach((fn, index) => {
            // 立即调用函数，启动异步任务
            fn()
                .then((value) => {
                    // 按索引顺序存储结果，保证最终顺序正确
                    results[index] = value;
                    resolveCount++;
                    
                    // 所有 Promise 都成功解析后，才解析最终的 Promise
                    if (resolveCount === functions.length) {
                        resolve(results);
                    }
                })
                .catch((err) => {
                    // 任何一个 Promise 被拒绝，立即拒绝整个 Promise
                    reject(err);
                });
        });
    });
};