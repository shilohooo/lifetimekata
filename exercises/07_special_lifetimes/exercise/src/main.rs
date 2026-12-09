use std::collections::HashSet;

/// 用静态生命周期表示一直存活到程序结束运行
struct UniqueWords {
    sentence: &'static str,
    unique_words: Vec<&'static str>,
}

impl UniqueWords {
    fn new(sentence: &'static str) -> UniqueWords {
        let unique_words = sentence
            .split(' ')
            .collect::<HashSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();

        UniqueWords {
            sentence,
            unique_words,
        }
    }

    /// '_ 隐式生命周期，输出引用的生命周期将自动被赋予与 self 相同的生命周期
    fn get_sorted_words(&'_ self) -> Vec<&str> {
        let mut unique_words = self.unique_words.clone();
        unique_words.sort();
        unique_words
    }
}

fn main() {
    let words = UniqueWords::new("the hound and the fox liked the son of the fox");
    let sorted_words = words.get_sorted_words();
    println!("{}", words.sentence);
    println!("{sorted_words:?}");
}
