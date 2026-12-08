//! Blackjack — lawan dealer di terminal dengan bankroll & taruhan.
//! Contoh: blackjack-game
//!         blackjack-game --seed 7 --auto   (satu tangan strategi dasar)

use tools_shared::{args, flag_value, has_flag, prompt, Rng};

#[derive(Clone, Copy)]
struct Card {
    rank: u8, // 1=A, 11=J, 12=Q, 13=K
    suit: char,
}

impl Card {
    fn label(&self) -> String {
        let r = match self.rank {
            1 => "A".to_string(),
            11 => "J".to_string(),
            12 => "Q".to_string(),
            13 => "K".to_string(),
            n => n.to_string(),
        };
        format!("{r}{}", self.suit)
    }
    fn bj_value(&self) -> usize {
        match self.rank {
            1 => 11,
            11..=13 => 10,
            n => n as usize,
        }
    }
}

/// total terbaik + soft (True bila satu Ace masih dihitung 11)
fn hand_value(cards: &[Card]) -> (usize, bool) {
    let mut total: usize = cards.iter().map(|c| c.bj_value()).sum();
    let mut aces = cards.iter().filter(|c| c.rank == 1).count();
    while total > 21 && aces > 0 {
        total -= 10;
        aces -= 1;
    }
    (total, aces > 0)
}

fn fmt_hand(cards: &[Card]) -> String {
    cards.iter().map(|c| c.label()).collect::<Vec<_>>().join(" ")
}

fn fmt_value(cards: &[Card]) -> String {
    let (total, soft) = hand_value(cards);
    if soft && total != 21 {
        format!("{}/{}", total - 10, total)
    } else {
        format!("{total}")
    }
}

fn build_deck(rng: &mut Rng) -> Vec<Card> {
    let mut deck: Vec<Card> = Vec::new();
    for suit in ['♠', '♥', '♦', '♣'] {
        for rank in 1..=13 {
            deck.push(Card { rank, suit });
        }
    }
    rng.shuffle(&mut deck);
    deck
}

#[derive(PartialEq)]
enum Outcome {
    PlayerBlackjack,
    PlayerWin,
    DealerWin,
    Push,
}

fn play_hand(
    deck: &mut Vec<Card>,
    bankroll: i64,
    bet: i64,
    auto: bool,
) -> (Outcome, i64) {
    let mut player: Vec<Card> = Vec::new();
    let mut dealer: Vec<Card> = Vec::new();
    for _ in 0..2 {
        player.push(deck.pop().expect("deck habis"));
        dealer.push(deck.pop().expect("deck habis"));
    }
    println!(
        "\nKamu: {} ({}) | Dealer: {} + ??",
        fmt_hand(&player),
        fmt_value(&player),
        dealer[0].label()
    );

    // blackjack alami
    let player_bj = hand_value(&player).0 == 21;
    let dealer_bj = hand_value(&dealer).0 == 21;
    if player_bj || dealer_bj {
        println!("Dealer membalik: {}", fmt_hand(&dealer));
        return match (player_bj, dealer_bj) {
            (true, true) => (Outcome::Push, 0),
            (true, false) => (Outcome::PlayerBlackjack, bet * 3 / 2),
            _ => (Outcome::DealerWin, -bet),
        };
    }

    loop {
        let (total, _) = hand_value(&player);
        if total > 21 {
            println!("Kamu bust dengan total {total}. Dealer menang -{bet}.");
            return (Outcome::DealerWin, -bet);
        }
        let action = if auto {
            if total < 17 { "hit" } else { "stand" }.to_string()
        } else {
            prompt(&format!("Kamu {} — hit/stand: ", fmt_value(&player)))
                .trim()
                .to_ascii_lowercase()
        };
        if action == "stand" {
            break;
        } else if action == "hit" {
            let c = deck.pop().expect("deck habis");
            println!("Kamu mengambil {}.", c.label());
            player.push(c);
            println!(
                "Sekarang: {} ({}) | Dealer: {} + ??",
                fmt_hand(&player),
                fmt_value(&player),
                dealer[0].label()
            );
        } else if auto {
            break;
        } else {
            println!("Ketik hit atau stand ya.");
        }
    }

    println!("Dealer membalik: {}", fmt_hand(&dealer));
    while hand_value(&dealer).0 < 17 {
        let c = deck.pop().expect("deck habis");
        println!("Dealer mengambil {}.", c.label());
        dealer.push(c);
    }
    let (p_total, _) = hand_value(&player);
    let (d_total, _) = hand_value(&dealer);
    println!(
        "Kamu {} vs Dealer {} ({})",
        p_total,
        fmt_hand(&dealer),
        d_total
    );
    let _ = bankroll;
    if d_total > 21 {
        println!("Dealer bust! Kamu menang +{bet}.");
        (Outcome::PlayerWin, bet)
    } else if p_total > d_total {
        println!("Kamu menang +{bet}.");
        (Outcome::PlayerWin, bet)
    } else if p_total < d_total {
        println!("Dealer menang -{bet}.");
        (Outcome::DealerWin, -bet)
    } else {
        println!("Seri (push), taruhan kembali.");
        (Outcome::Push, 0)
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("blackjack-game — lawan dealer, bankroll mulai 1000. Blackjack membayar 3:2.");
        println!("  --seed N   deck deterministik");
        println!("  --auto     mainkan satu tangan otomatis (strategi dasar <17 hit)");
        return;
    }
    let mut rng = match flag_value(&a, "--seed").and_then(|v| v.parse::<u64>().ok()) {
        Some(s) => Rng::new(s),
        None => Rng::from_system(),
    };
    let auto = has_flag(&a, "--auto");
    let mut bankroll: i64 = 1000;
    let (mut wins, mut losses, mut pushes) = (0usize, 0usize, 0usize);

    loop {
        if bankroll <= 0 {
            println!("\nBankroll habis. Game over — main lagi dari awal dengan menjalankan ulang.");
            break;
        }
        let mut deck = build_deck(&mut rng);
        let bet: i64 = if auto {
            100.min(bankroll)
        } else {
            let input = prompt(&format!(
                "\nBankroll Rp{bankroll} — taruhan (default 100, q keluar): "
            ));
            if input.trim().eq_ignore_ascii_case("q") {
                break;
            }
            input.trim().parse::<i64>().unwrap_or(100).clamp(1, bankroll)
        };
        let (outcome, delta) = play_hand(&mut deck, bankroll, bet, auto);
        bankroll += delta;
        match outcome {
            Outcome::PlayerBlackjack | Outcome::PlayerWin => wins += 1,
            Outcome::DealerWin => losses += 1,
            Outcome::Push => pushes += 1,
        }
        println!("Bankroll sekarang: Rp{bankroll} | Menang {wins} Kalah {losses} Seri {pushes}");
        if auto {
            break;
        }
        let again = prompt("Main lagi? (y/n): ");
        if !again.trim().eq_ignore_ascii_case("y") {
            break;
        }
    }
    println!("Akhir sesi — bankroll Rp{bankroll}, menang {wins}, kalah {losses}, seri {pushes}.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hand_values() {
        let c = |rank: u8| Card { rank, suit: '♠' };
        assert_eq!(hand_value(&[c(1), c(13)]), (21, true));
        assert_eq!(hand_value(&[c(1), c(9)]), (20, true));
        assert_eq!(hand_value(&[c(1), c(9), c(5)]), (15, false));
        assert_eq!(hand_value(&[c(10), c(5), c(8)]), (23, false));
    }
}
