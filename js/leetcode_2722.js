
/**
 * 要求根据 id 字段合并两个对象数组。核心是处理相同 id 对象的属性合并，
 * 并确保最终结果按 id 升序排列。一个高效且清晰的解法是借助 Map 数据结构
 */

/**
 * @param {Array} arr1
 * @param {Array} arr2
 * @return {Array}
 */
var join = function(arr1, arr2) {
    const map = new Map();

    // 1. 将 arr1 的所有对象存入 Map
    for (const obj of arr1) {
        // 使用浅拷贝避免直接修改原对象
        map.set(obj.id, { ...obj });
    }

    // 2. 遍历 arr2，进行合并或新增
    for (const obj of arr2) {
        if (map.has(obj.id)) {
            // 合并属性，arr2 的属性覆盖 arr1 的
            const existingObj = map.get(obj.id);
            map.set(obj.id, { ...existingObj, ...obj });
        } else {
            // arr2 中独有的 id，直接存入
            map.set(obj.id, { ...obj });
        }
    }

    // 3. 转换为数组并按 id 升序排序
    return Array.from(map.values()).sort((a, b) => a.id - b.id);
};
