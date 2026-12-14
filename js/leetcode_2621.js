
/**
 * @param {number} millis
 * @return {Promise}
 * 
 * 法一：简洁写法
 */
async function sleep(millis) {
    return new Promise(resolve => setTimeout(resolve, millis));
}

/**
 * @param {number} millis
 * @return {Promise}
 * 
 * 法二：await 写法
 */
async function sleep(millis) {
    await new Promise(resolve => setTimeout(resolve, millis));
    return millis;
}

/**
 * @param {number} millis
 * @return {Promise}
 * 
 * 法三：更显式的 Promise 构造
 */
async function sleep(millis) {
    return new Promise((resolve, reject) => {
        setTimeout(() => {
            resolve(millis);
        }, millis);
    });
}