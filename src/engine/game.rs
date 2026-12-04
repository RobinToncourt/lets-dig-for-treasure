use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

use crate::engine::{
    Action,
    ActionResult,
    AmbiguousSize,
    CardView,
    GameOver,
    LetsDigForTreasure,
    PerPile,
    Player,
    PlayerId,
    PlayerNames,
    PlayerView,
    Prompt,
    Score,
    card::Card, //
};

/*
 * Game stage.
 */

#[derive(Debug)]
enum DrawingStage {
    /// The game requires the player to draw at this stage.
    FirstDrawCard,
    /// The player can draw.
    DrawCard,
    /// The player has to select another player.
    SelectAnotherPlayer,
    /// The player has to choose to use a dog.
    UseDog,
}

#[derive(Debug)]
enum CollectStage {
    /// The player has to select another player.
    SelectAnotherPlayer,
    /// The player has to choose a pile.
    SelectAPile,
    /// The player tells if he wants to use the card.
    UseCard,
}

/// Indicate in which stage the game and is waiting for a `PlayerAction` to advance.
#[derive(Debug)]
enum Stage {
    /// The drawing stage.
    Drawing(DrawingStage),
    /// The cards are added to the active player collection.
    CollectCards(CollectStage),
    /// The game is over.
    GameOver,
}

type ExcavationPile = Vec<Card>;

#[derive(Debug)]
pub struct Game {
    rng: ChaCha8Rng,
    players: Vec<Player>,
    active_player: PlayerId,
    /// Indicates how many new turn the active player will take.
    remaining_new_turn: usize,
    excavation_piles: PerPile<ExcavationPile>,
    discard_pile: Vec<Card>,
    stage: Stage,
    turn_number: usize,
    loto_ticket_collected_on_last_turn: bool,
}
impl LetsDigForTreasure for Game {
    fn new(seed: <ChaCha8Rng as SeedableRng>::Seed, player_names: PlayerNames) -> Self
    where
        Self: Sized,
    {
        let players: Vec<Player> = player_names
            .0
            .into_iter()
            .enumerate()
            .map(|(id, name)| Player::new(id, name))
            .collect();
        let active_player = players[0].id;
        Self {
            rng: ChaCha8Rng::from_seed(seed),
            players,
            active_player,
            remaining_new_turn: 0,
            // TODO: create the piles.
            excavation_piles: PerPile([const { Vec::new() }; 3]),
            // 30 because there is 120 cards and 30 * 2 * 2 = 120, Vec growth is capacity *2.
            discard_pile: Vec::with_capacity(30),
            stage: Stage::Drawing(DrawingStage::FirstDrawCard),
            turn_number: 0,
            loto_ticket_collected_on_last_turn: false,
        }
    }

    fn active_player(&self) -> PlayerView {
        todo!()
    }

    fn players(&self) -> Vec<PlayerView> {
        todo!()
    }

    fn collection(&self, player: PlayerId) -> Vec<CardView> {
        todo!()
    }

    fn turn_dig_out_cards(&self) -> Vec<CardView> {
        todo!()
    }

    fn excavation_pile_sizes(&self) -> PerPile<AmbiguousSize> {
        todo!()
    }

    fn pending(&self) -> Option<Prompt> {
        todo!()
    }

    fn do_player_action(&mut self, action: Action) -> ActionResult {
        todo!()
    }

    fn game_result(&self) -> Option<GameOver> {
        todo!()
    }

    fn scores(&self) -> Vec<Score> {
        todo!()
    }
}
