
/**
 * 要求接收两个 Promise，返回它们解析值之和的新 Promise。
 * 核心是使用 Promise.all 并行等待两个 Promise 完成，再求和
 */

/**
 * @param {Promise} promise1
 * @param {Promise} promise2
 * @return {Promise}
 */
var addTwoPromises = async function(promise1, promise2) {
    const [a, b] = await Promise.all([promise1, promise2]);
    return a + b;
};