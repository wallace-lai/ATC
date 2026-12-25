
/**
 * 要求设计一个 EventEmitter 类，支持事件的订阅、取消订阅和触发。
 * 核心在于使用哈希表（Map 或普通对象）为每个事件名维护一个回调函数列表，
 * 并保证回调按订阅顺序执行
 */

class EventEmitter {
    constructor() {
        // 事件名 -> 回调函数数组
        this.events = new Map();
    }
    
    /**
     * @param {string} eventName
     * @param {Function} callback
     * @return {Object}
     */
    subscribe(eventName, callback) {
        if (!this.events.has(eventName)) {
            this.events.set(eventName, []);
        }

        const callbacks = this.events.get(eventName);
        callbacks.push(callback);
        
        return {
            unsubscribe: () => {
                const idx = callbacks.indexOf(callback);
                if (idx != -1) {
                    callbacks.splice(idx, 1);
                }
            }
        };
    }
    
    /**
     * @param {string} eventName
     * @param {Array} args
     * @return {Array}
     */
    emit(eventName, args = []) {
        if (!this.events.has(eventName)) {
            return [];
        }

        return this.events.get(eventName)
            .map(callback => callback(...args));
    }
}
