// ライブラリから Dollar をインポート
use money::Dollar;

#[cfg(test)]
mod tests {
    // 親スコープからのインポート（Dollar を含む）
    use super::*;

    #[test]
    fn test_multiplication() {
        let mut five = Dollar::new(5);
        five.times(2);
        assert_eq!(five.amount, 10);
    }
}