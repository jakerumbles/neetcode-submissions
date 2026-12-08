impl Solution {
    pub fn max_profit(prices: Vec<i32>) -> i32 {
        // Edge case
        let len = prices.len();
        if len == 1 {
            return 0;
        } 
        
        // Sliding window loop; len >= 2
        //  b  s
        // [10,1,5,6,7,1]
        //  b   s        
        // [4,6,2,8,1]
        //  b s
        // [7,1,5,3,6,4]
        let mut max_profit: i32 = 0;

        let mut buy: usize = 0;
        // let mut sell: usize = 1;
        
        for sell in 1..len {
            println!("buy: {buy}, sell: {sell}");
            let profit = prices[sell] - prices[buy];

            if profit > 0 && profit > max_profit {
                max_profit = profit;
            }

            // Move section
            if prices[sell] < prices[buy] {
                buy = sell;
            }
        }
        
        return max_profit;
    }
}
