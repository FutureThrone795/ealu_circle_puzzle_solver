use std::fmt::{Debug, Formatter};

#[derive(Clone)]
struct Circle {
    pub fill: u8,
    pub capacity: u8
}

#[derive(Clone, Copy)]
enum Move {
    TransferLeftLeft,
    TransferLeftRight,
    Rotate,
    TransferRightLeft,
    TransferRightRight
}

impl Debug for Move {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), std::fmt::Error> { 
        //return write!(f, "\n    {}\n{} {}   {} {}\n   {} {}\n{:?}\n", 
        match self {
            Move::TransferLeftLeft => {
                return write!(f, "0");
            },
            Move::TransferLeftRight => {
                return write!(f, "1");
            },
            Move::Rotate => {
                return write!(f, "2");
            },
            Move::TransferRightLeft => {
                return write!(f, "3");
            },
            Move::TransferRightRight => {
                return write!(f, "4");
            }
        }
    }
}

#[derive(Clone)]
struct GameState {
    pub main_circles: [Circle; 5],
    pub main_circles_ptr: usize,
    pub left_circle: Circle,
    pub right_circle: Circle,

    pub moves: Vec<Move>
}

impl Debug for GameState {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), std::fmt::Error> { 
        return write!(f, "\n    {}\n{} {}   {} {}\n   {} {}\n{:?}\n", 
            self.main_circles[GameState::main_circle_index(0, self.main_circles_ptr)].fill,

            self.left_circle.fill,
            self.main_circles[GameState::main_circle_index(4, self.main_circles_ptr)].fill,
            self.main_circles[GameState::main_circle_index(1, self.main_circles_ptr)].fill,
            self.right_circle.fill,

            self.main_circles[GameState::main_circle_index(3, self.main_circles_ptr)].fill,
            self.main_circles[GameState::main_circle_index(2, self.main_circles_ptr)].fill,

            self.moves
        );
    }
}

impl GameState {
    fn get_descriptive_tuple(&self) -> (u8, u8, u8, u8, u8, u8, u8) {
        return (
            self.main_circles[GameState::main_circle_index(0, self.main_circles_ptr)].fill,
            self.main_circles[GameState::main_circle_index(1, self.main_circles_ptr)].fill,
            self.main_circles[GameState::main_circle_index(2, self.main_circles_ptr)].fill,
            self.main_circles[GameState::main_circle_index(3, self.main_circles_ptr)].fill,
            self.main_circles[GameState::main_circle_index(4, self.main_circles_ptr)].fill,
            self.left_circle.fill,
            self.right_circle.fill
        );
    }

    /*
          0
        4   1
         3 2
    */

    fn main_circle_index(index: usize, main_circles_ptr: usize) -> usize {
        return (index + main_circles_ptr) % 5;
    }

    fn has_won(&self) -> bool {
        return self.main_circles[0].fill == 2 && self.main_circles[1].fill == 2 && self.main_circles[2].fill == 2 && self.main_circles[3].fill == 2 && self.main_circles[4].fill == 2;
    }

    fn rotate(&mut self) {
        self.main_circles_ptr = self.main_circles_ptr.wrapping_sub(1);
        if self.main_circles_ptr > 4 {
            self.main_circles_ptr = 4;
        }
    }

    fn transfer_get_recieving_giving(&mut self, mov: Move) -> (&mut Circle, &mut Circle) {
        match mov {
            Move::TransferLeftLeft => {
                return (&mut self.main_circles[GameState::main_circle_index(4, self.main_circles_ptr)], &mut self.left_circle);
            },
            Move::TransferLeftRight => {
                return (&mut self.left_circle, &mut self.main_circles[GameState::main_circle_index(4, self.main_circles_ptr)]);
            },
            Move::TransferRightLeft => {
                return (&mut self.right_circle, &mut self.main_circles[GameState::main_circle_index(1, self.main_circles_ptr)]);
            },
            Move::TransferRightRight => {
                return (&mut self.main_circles[GameState::main_circle_index(1, self.main_circles_ptr)], &mut self.right_circle);
            },
            _ => {
                panic!();
            }
        }
    }
    fn transfer_amount(giving_circle: &mut Circle, recieving_circle: &mut Circle) -> u8 {
        return (recieving_circle.capacity - recieving_circle.fill).min(giving_circle.fill);
    }
    fn transfer(giving_circle: &mut Circle, recieving_circle: &mut Circle) {
        let amount_transfered = GameState::transfer_amount(giving_circle, recieving_circle);
        giving_circle.fill -= amount_transfered;
        recieving_circle.fill += amount_transfered;
    }

    fn make_move(&mut self, move_to_make: Move) {
        match move_to_make {
            Move::TransferLeftLeft |
            Move::TransferLeftRight |
            Move::TransferRightLeft |
            Move::TransferRightRight => {
                let giving_recieving = self.transfer_get_recieving_giving(move_to_make);
                GameState::transfer(giving_recieving.0, giving_recieving.1);
            }
            Move::Rotate => {
                self.rotate();
            },
        }

        self.moves.push(move_to_make);
    }

    fn last_move(&self) -> Option<&Move> {
        return self.moves.last();
    }

    fn split_realities(&mut self) -> Vec<GameState> {
        let mut new_realities: Vec<GameState> = vec![];
        
        let moves_to_split_on: [Option<Move>; 5];
        match self.last_move() {
            None => {
                moves_to_split_on = [Some(Move::Rotate), Some(Move::TransferLeftLeft), Some(Move::TransferLeftRight), Some(Move::TransferRightLeft), Some(Move::TransferRightRight)];
            },
            Some(mov) => {
                match mov {
                    Move::TransferLeftLeft | Move::TransferLeftRight => {
                        moves_to_split_on = [Some(Move::Rotate), Some(Move::TransferRightLeft), Some(Move::TransferRightRight), None, None];
                    },
                    Move::TransferRightLeft | Move::TransferRightRight => {
                        moves_to_split_on = [Some(Move::Rotate), None, None, None, None];
                    },
                    Move::Rotate => {
                        moves_to_split_on = [Some(Move::Rotate), Some(Move::TransferLeftLeft), Some(Move::TransferLeftRight), Some(Move::TransferRightLeft), Some(Move::TransferRightRight)];
                    }
                }
            }
        }

        for split_move in moves_to_split_on {
            match split_move {
                None => {
                    continue;
                },
                Some(mov) => {
                    match mov {
                        Move::Rotate => {},
                        _ => {
                            let giving_recieving = self.transfer_get_recieving_giving(mov);
                            if GameState::transfer_amount(giving_recieving.0, giving_recieving.1) == 0 {
                                // The transfer wouldn't do anything, so skip it
                                continue;
                            }
                        }
                    }

                    let mut new_reality = self.clone();
                    new_reality.make_move(mov);
                    new_realities.push(new_reality);
                }
            }
        }

        return new_realities;
    }
}

fn main() {
    let starting_game_state = GameState {
        main_circles: [
            Circle { fill: 4, capacity: 4 },
            Circle { fill: 4, capacity: 4 },
            Circle { fill: 0, capacity: 4 },
            Circle { fill: 0, capacity: 4 },
            Circle { fill: 4, capacity: 4 }
        ],
        main_circles_ptr: 0,
        left_circle: Circle { fill: 0, capacity: 3 },
        right_circle: Circle { fill: 1, capacity: 4 },
        moves: vec![]
    };

    let mut realities: Vec<GameState> = vec![starting_game_state];

    loop {
        let mut new_realities: Vec<GameState> = vec![];

        for game_state in &mut realities {
            if game_state.has_won() {
                println!("Shortest Winning Gamestate Has Been Found!");
                println!("{:?}", game_state.moves);
                return;
            }

            new_realities.append(&mut game_state.split_realities());
        }

        for game_state in new_realities {
            let descriptive_tuple = game_state.get_descriptive_tuple();
            match realities.binary_search_by(|x| x.get_descriptive_tuple().cmp(&descriptive_tuple)) {
                Ok(index) => {
                    if realities[index].moves.len() > game_state.moves.len() {
                        realities[index] = game_state;
                    }
                },
                Err(index) => {
                    realities.insert(index, game_state);
                }
            }
        }

        println!("Loop completed. Total realities: {}", realities.len());
    }
}
