use std::{
    io::{
        self,
        Write,
    },
};

fn find_all_permutation(arr: &[i32], size: usize, per_arr: &mut Vec<Vec<i32>>, temp_arr: &mut Vec<i32>, visited: &mut Vec<bool>) {
    // println!("size: {} | arr_len: {}", size, arr.len());
    if size == arr.len() {
        per_arr.push(Vec::clone(temp_arr));
        return;
    }

    for x in 0..arr.len() {

        if !visited[x] {
            visited[x] = true;
            temp_arr.push(arr[x]);
            find_all_permutation(arr, size + 1, per_arr, temp_arr, visited);
            temp_arr.pop();
            visited[x] = false;
        }

    }

}

fn main() {
    let mut buf: String = String::new();

    print!("Enter the size of the array: ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut buf).unwrap();

    let size: usize = if let Ok(x) = buf.trim().parse() {x} else {0};
    let mut arr: Vec<i32> = vec![-1; size];

    println!("Enter the elements of array below: ");

    for x in 0..size {
        buf.clear();
        io::stdin().read_line(&mut buf).unwrap();
        arr[x] = if let Ok(xs) = buf.trim().parse() {xs} else {-1};
    }

    // let arr: Vec<i32> = vec![1];
    let mut visited: Vec<bool> = vec![false; size];
    let mut temp: Vec<i32> = Vec::with_capacity(size);
    let mut per_arr: Vec<Vec<i32>> = Vec::new();

    find_all_permutation(&arr, 0, &mut per_arr, &mut temp, &mut visited);

    println!("Permutation: {:?}", per_arr);
}
