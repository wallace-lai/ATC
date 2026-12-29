
/**
 * 链式调用的核心在于：每个操作方法在执行完计算后，都返回当前实例（this）。
 * 这样，对返回值的下一次方法调用，操作的仍然是同一个对象，
 * 从而形成 calc.add(5).multiply(2).getResult() 这样的连续调用链
 */

class Calculator {
    /**
     * @param {number} value
     */
    constructor(value) {
        this.result = value;
    }

    /**
     * @param {number} value
     * @return {Calculator}
     */
    add(value) {
        this.result += value;
        return this;   // 返回当前实例，支持链式调用
    }

    /**
     * @param {number} value
     * @return {Calculator}
     */
    subtract(value) {
        this.result -= value;
        return this;
    }

    /**
     * @param {number} value
     * @return {Calculator}
     */
    multiply(value) {
        this.result *= value;
        return this;
    }

    /**
     * @param {number} value
     * @return {Calculator}
     */
    divide(value) {
        if (value === 0) {
            throw new Error("Division by zero is not allowed");
        }
        this.result /= value;
        return this;
    }

    /**
     * @param {number} value
     * @return {Calculator}
     */
    power(value) {
        this.result **= value;  // 或使用 Math.pow(this.result, value)
        return this;
    }

    /**
     * @return {number}
     */
    getResult() {
        return this.result;
    }
}