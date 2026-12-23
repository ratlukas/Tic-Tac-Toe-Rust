use std::io;
use rand::RngExt;
use colored_text::Colorize;

fn print_board(board: &mut [[char; 3]; 3]) {
    let mut  row_number = 1;
    println!("   A  B  C");
    for row in board {
        let mut square_number = 1;
        for square in row {
            match square_number {
                1 => print!("{} {} | ", row_number, square),
                2 => print!("{} | ", square),
                3 => print!("{}\n", square),
                _ => print!("Something is fucked up")

            }
            square_number += 1;
        }
        match row_number{
            1 => println!("  ---------"),
            2 => println!("  ---------"),
            3 => println!(""),
            _ => println!("Yo code shit"),
        }
        row_number += 1;
    }
}

fn col_to_usize(col: String) -> usize {
    let str_col = col.trim();
    match str_col {
        "a" => return 0,
        "b" => return  1,
        "c" => return 2,
        _ => return 0,
    }
}

fn row_to_usize(row: String) -> usize {
    let mut row_num: usize = row.trim().parse().unwrap();
    row_num -= 1;
    return row_num;
}

fn place_char(board: &mut [[char; 3]; 3], row: usize, col: usize, turn: &str) {
    let character = if turn == "player" {'X'} else {'O'};
    board[row][col] = character;
}

fn is_occupied(board: &mut [[char; 3]; 3], row: String, col: String, player: &str) -> bool {
    let row_num: usize = row_to_usize(row);
    let col_num: usize = col_to_usize(col);
    if board[row_num][col_num] == ' ' {
        place_char(board, row_num, col_num, player);
        return false;
    }
    else {
        return true;
    }
}

fn check_input(row: &str, col: &str, ) -> bool {
    let valid_row = ["1", "2", "3"];
    let valid_col = ["a", "b", "c"];
    if valid_row.contains(&row.trim()) && valid_col.contains(&col.to_lowercase().trim()) {
        return true;
    }
    else {
        return false;
    }
}

fn is_win(board: &mut [[char; 3]; 3], player: &str) -> bool {
    let checkable: char = if player == "player" {'X'} else {'O'};
    let mut i: usize = 0;
    while i < 3 {
        if board[i][0] == checkable && board[i][1] == checkable && board[i][2] == checkable {
            return true;
        }
        if board[0][i] == checkable && board[1][i] == checkable && board[2][i] == checkable {
            return true;
        }
        i += 1;
    }
    if board[0][0] == checkable && board[1][1] == checkable && board[2][2] == checkable {
        return true;
    }
    if board[0][2] == checkable && board[1][1] == checkable && board[2][0] == checkable {
        return true;
    }
    return false;
} 

fn player_turn(board: &mut [[char; 3]; 3]) {
    let mut input_row;
    let mut input_column;
    loop {
        println!("Enter row number: ");
        input_row = String::new();
        io::stdin().read_line(&mut input_row).expect("something is wrong here...");
        println!("Enter column letter: ");
        input_column = String::new();
        io::stdin().read_line(&mut input_column).expect("something is wrong here...");
        if check_input(input_row.as_str(), &input_column.as_str()) {
            if !is_occupied(board, input_row, input_column, "player") {
                break;
            }
            else {
                println!("Square is already occupied, try again")
            }
        }
        else {
            println!("Invalid input, try again")
        }
    }
    print_board(board);
}

fn player2_turn(board: &mut [[char; 3]; 3], multiplayer: bool) {
    if multiplayer {
        loop {
            let mut rng = rand::rng();
            let row: i32 = rng.random_range(0..3);
            let column_index: usize = rng.random_range(0..3);
            let column = ["a", "b", " c"];
            if check_input(&row.to_string(), &column[column_index].to_string()) {
                if !is_occupied(board, row.to_string(), column[column_index].to_string(), "second_player") {
                    break;
                }
            }
        }
    }
    println!("AI is thinking...\n");
    std::thread::sleep(std::time::Duration::from_secs(1));
    print_board(board);
}

fn play_game(board: &mut [[char; 3]; 3]) {
    let multiplayer = true;
    print_board(board);
    loop {
        player_turn(board);
        if is_win(board, "player") { 
            println!("{}", "YOU WON!".on_green());
            break;
        }
        player2_turn(board, multiplayer);
        if is_win(board, "second_player") {
            println!("{}", "YOU LOST!".on_red());
            break;
        }
    }
}

fn main() {
    let board: &mut [[char; 3]; 3] = &mut [[' ', ' ', ' '], [' ', ' ', ' '], [' ', ' ', ' ']];
    play_game(board);
}