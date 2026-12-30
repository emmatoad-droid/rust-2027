use rand::prelude::IndexedRandom;

struct Word<'a> {
    word: &'a str,
    meaning: &'a str,
}

fn pick_word() {
    let words = [
        Word {
            word: "SPARK",
            meaning: "Curiosity, creativity and keeping the ideas alive.",
        },
        Word {
            word: "GROW",
            meaning: "Develop, experiment and put down roots.",
        },
        Word {
            word: "GLOW",
            meaning: "Radiate warmth without forcing anything.",
        },
        Word {
            word: "BEACON",
            meaning: "Offer direction and steady encouragement.",
        },
        Word {
            word: "SIGNAL",
            meaning: "Find meaning amongst the noise.",
        },
        Word {
            word: "ROOT",
            meaning: "Build foundations and establish yourself.",
        },
        Word {
            word: "EXPLORE",
            meaning: "Follow curiosity into unfamiliar territory.",
        },
        Word {
            word: "CREATE",
            meaning: "Make things simply because you can.",
        },
        Word {
            word: "DISCOVER",
            meaning: "Stay open to unexpected possibilities.",
        },
        Word {
            word: "THRIVE",
            meaning: "Make room for a life that feels fulfilling.",
        },
        Word {
            word: "WONDER",
            meaning: "Never lose the joy of asking why.",
        },
        Word {
            word: "IGNITE",
            meaning: "Give interesting ideas the chance to catch fire.",
        },
    ];

    let mut rng = rand::rng();
    let selected = words.choose(&mut rng).expect("Word bank is empty!");

    println!();
    println!("⚡ ============================== ⚡");
    println!("          WORD OF THE YEAR");
    println!("                2027");
    println!("⚡ ============================== ⚡");
    println!();
    println!("          ✨ {} ✨", selected.word);
    println!();
    println!("  {}", selected.meaning);
    println!();
    println!("       KEEP CURIOUS. KEEP CREATING.");
    println!();
}

fn main() {
    pick_word();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_word_of_the_year() {
        pick_word();
    }
}
