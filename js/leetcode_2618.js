
/**
 * 
 * @param {*} obj 
 * @param {*} classFunction 
 * @returns 
 * 
 * 法一：迭代遍历
 * 思路：使用 while 循环和 Object.getPrototypeOf() 逐层向上查找。
 */
var checkIfInstanceOf = function(obj, classFunction) {
    // 边界检查
    if (obj === null || obj === undefined || typeof classFunction !== 'function') {
        return false;
    }

    // 处理原始类型（如数字、字符串等），将其装箱
    if (typeof obj !== 'object' && typeof obj !== 'function') {
        obj = Object(obj);
    }

    // 沿着原型链向上遍历
    while (obj !== null) {
        if (Object.getPrototypeOf(obj) === classFunction.prototype) {
            return true;
        }
        obj = Object.getPrototypeOf(obj);
    }

    return false;
};

/**
 * 
 * @param {*} obj 
 * @param {*} classFunction 
 * 
 * 法二：递归实现
 * 思路：和法一一致，不过使用递归代替迭代
 */

var check = function(obj, classFunction) {
    if (obj === null || obj === undefined || typeof classFunction !== 'function') {
        return false;
    }

    if (typeof obj != 'object' && typeof obj !== 'function') {
        obj = Object(obj);
    }

    if (Object.getPrototypeOf(obj) === classFunction.prototype) {
        return true;
    }

    return check(Object.getPrototypeOf(obj), classFunction);
};

var checkIfInstanceOf = function(obj, classFunction) {
    return check(obj, classFunction);
};

/**
 * 
 * @param {*} obj 
 * @param {*} classFunction 
 * 
 * 法三：直接使用 instanceof 运算符
 */
var checkIfInstanceOf = function(obj, classFunction) {
    if (obj === null || obj === undefined || typeof classFunction !== 'function') {
        return false;
    }

    return Object(obj) instanceof classFunction;
};