
/**
 * 实现一个 cancellable 函数，它接收一个生成器函数，
 * 并返回一个包含取消函数与Promise的数组。核心在于
 * 手动驱动生成器，并在 Promise 解析或拒绝时，将结果或错误
 * 相应地传回生成器。
 */

/**
 * @param {Generator} generator
 * @return {[Function, Promise]}
 */
var cancellable = function(generator) {
    let cancel;
    const promise = new Promise((resolve, reject) => {
        // run 函数用于推进生成器，val 是传给生成器的值，method 是调用的方法名
        const run = (val, method = 'next') => {
            let result;
            try {
                result = generator[method](val);
            } catch (err) {
                // 生成器内部抛出的错误（未被捕获）直接导致外层 Promise 拒绝
                return reject(err);
            }

            const { value, done } = result;
            if (done) {
                // 生成器执行完毕，解析其返回值
                return resolve(value);
            }

            // 当前 yield 出来的值是一个 Promise
            value.then(
                resolvedValue => {
                    // Promise 成功，用 next 把结果传回生成器
                    run(resolvedValue, 'next');
                },
                rejectedError => {
                    // Promise 失败，用 throw 把错误抛回生成器
                    // 如果生成器内部没有 try...catch，错误会冒泡到外层的 catch 中
                    run(rejectedError, 'throw');
                }
            );
        };

        // 取消函数：向生成器抛入 "Cancelled" 错误
        cancel = (msg = 'Cancelled') => {
            run(msg, 'throw');
        };

        // 启动生成器
        run(undefined, 'next');
    });

    return [cancel, promise];
};