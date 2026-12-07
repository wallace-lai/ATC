## 一、`partition_point` 算法

`partition_point` 算法：在已分区的序列里，找到第一个使谓词 `pred(a[i])` 返回 `false` 的索引。即 `true` 和 `false` 区的分界点。

```c
// pred 返回 true 表示元素属于“前半区”，false 表示属于“后半区”
// 目标：返回第一个 pred(a[i]) == false 的小标
typedef bool (*Pred)(int);
```

### 1. 左闭右开区间 `[l, r)`

```c
// 不变量：l的左边（不含l）全部为true，r及其右边全部为false
// 答案：落在[l, r]中，r本身可能是答案本身，表示全部为true
// 初始调用：l = 0, r = n
// 空区间条件：l == r
int partition_point_half_open(int a[], int l, int r, Pred pred)
{
    while (l < r) {
        int m = l + (r - l) / 2;
        if (pred(a[m])) {
            // 下标 m 满足，因此答案肯定在 m 的右边
            l = m + 1;
        } else {
            // 下标 m 不满足，m 是候选答案，保留
            r = m;
        }
    }

    // 循环结束条件：l == r
    return l;
}
```

### 2. 左闭右闭区间 `[l, r]`

```c
// 不变量：l的左边（不含l）全部为 true，r的右边（不含r）全部为 false
// 答案：可能落在 [l, r+1]中，r+1表示全部为 true
// 初始调用：l = 0, r = n - 1
// 空区间条件 l > r
int partition_point_closed(int a[], int l, int r, Pred pred)
{
    while (l <= r) {
        int m = l + (r - l) / 2;
        if (pred(a[m])) {
            // 下标 m 满足，答案肯定 > m
            l = m + 1;
        } else {
            // 下标 m 不满足，答案肯定 <= m
            r = m - 1;
        }
    }

    // 结束时 l = r + 1，即第一个 false 的位置
    return l;
}
```

### 3. 开区间 `(l, r)`

```c
// 不变量：l及其左边全部为 true，r及其右边全部为 false；
// 答案：l和r本身是哨兵，不参与比较，答案被夹在它们之间
// 初始调用：l = -1, r = n
// 空区间条件：r - 1 == 1
// 这种写法的精髓在于：l永远指向最后一个 true，r永远指向第一个 false，循环
// 结束后，r就是答案
int partition_point_open(int a[], int l, int r, Pred pred)
{
    while (r - l > 1) {
        int m = l + (r - l) / 2;
        if (pred(a[m])) {
            l = m;
        } else {
            r = m;
        }
    }

    return r;
}
```

### 总结

三种写法的差异不是算法不同，而是二分不变量（invariant）的定义不同。只要保证：

1. 每次迭代都缩小非空区间；
2. 区间外的一侧全部为 true、另一侧全部为 false；
3. 循环结束时返回夹在两者之间的那个索引

结果就必然正确。初值、循环条件、更新规则三者必须配套，这是避免二分边界 bug 的根本。

## 二、普通二分查找

版本 A：返回存在性 + 任意一个匹配位置

```c
int binary_search(int a[], int n, int t)
{
    int idx = partition_point_half_open(a, 0, n, [t](int v) { return v < t; });
    if (idx < n && a[idx] == t) {
        // idx是第一个满足 a[idx] >= t 的下标
        return idx;
    }
    return -1;
}
```

版本 B：只关心是否存在

```c
bool binary_search(int a[], int n, int t)
{
    int idx = partition_point_half_open(a, 0, n, [t](int v) { return v < t; });
    return idx < n && a[idx] == t;
}
```

## 三、`lower_bound`函数

`lower_bound`函数：返回第一个 `>= t` 的位置

```c
int lower_bound(int a[], int n, int t)
{
    return partition_point_half_open(a, 0, n, [t](int v) { return v < t; });
}
```

## 四、`upper_bound`函数

`upper_bound`函数：返回第一个 `> t` 的位置

```c
int upper_bound(int a[], int n, int t)
{
    return partition_point_half_open(a, 0, n, [t](int v) { return v <= t; });
}
```

## 五、总结

|想要找的位置|实现方式|
|---|---|
|第一个 `>= t`|`lower_bound(a, n, t)`|
|第一个 `> t`|`upper_bound(a, n, t)`|
|第一个 `== t`|`i = lower_bound(a, n, t)`，再检查 `a[i] == t`|
|最后一个 `== t`|`i = upper_bound(a, n, t) - 1`，再检查 `a[i] == t`|
|最后一个 `<= t`|`upper_bound(a, n, t) - 1`|
|最后一个 `< t`|`lower_bound(a, n, t) - 1`|

注意：得到的位置可能越界，比如 `-1` 或 `len(nums)`，使用前要判断。