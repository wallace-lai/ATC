
/**
 * @param {number} rowsCount
 * @param {number} colsCount
 * @return {Array<Array<number>>}
 * 
 * 法一：坐标映射法
 * 思路：直接找出原数组下标 i 与目标矩阵坐标 (row, col) 之间的数学关系，一次性填充
 */
Array.prototype.snail = function(rowsCount, colsCount) {
    if (rowsCount * colsCount != this.length) {
        return [];
    }

    // 初始化 rowsCount × colsCount 的矩阵
    const ans = new Array(rowsCount).fill().map(
        () => new Array(colsCount).fill(0)
    );

    for (let i = 0; i < this.length; i++) {
        const col = Math.floor(i / rowsCount);  // 当前元素属于哪一行
        const off = i % rowsCount;              // 当前元素在列中的偏移

        // 偶数列：从上到下（row = offset）
        // 奇数列：从下到上（row = rowsCount - 1 - off）
        const row = col % 2 === 0 ? off : rowsCount - 1 - off;

        ans[row][col] = this[i];
    }

    return ans;
}