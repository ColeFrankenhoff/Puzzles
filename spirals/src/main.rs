fn main() {
    let mut array = vec![vec![0; 5]; 5];

    #[allow(clippy::needless_range_loop)]
    for x in 0..5 {
        for y in 0..5 {
            array[x as usize][y as usize] = y + 5 * x;
        }
    }

    two_dimensional_spiral(array, 5);
}

// Nonrecursive
fn two_dimensional_spiral(target: Vec<Vec<i32>>, side_length: i32) {
    let end_distance = side_length / 2 + 1;
    let center = (side_length / 2, side_length / 2);

    print!("{}", target[center.0 as usize][center.1 as usize]);
    for x in 1..end_distance {
        let start_position = (side_length / 2 + x, side_length / 2);
        let mut cur_position = (side_length / 2 + x, side_length / 2);
        let mut dx = 0;
        let mut dy = 1;

        loop {
            print!(
                "{}, ",
                target[cur_position.0 as usize][cur_position.1 as usize]
            );
            cur_position.0 += dx;
            cur_position.1 += dy;
            if (cur_position.0 - center.0).abs() == (cur_position.1 - center.1).abs() {
                let temp = dy;
                dy = dx;
                dx = -temp;
            }

            if cur_position == start_position {
                break;
            }
        }
    }
}
