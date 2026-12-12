use todo::List;

fn main() {
    let mut tasks = List::default();
    let id = tasks.add(String::from("读第 8 页")).unwrap();
    println!("完成前 {:?}", tasks.items());
    tasks.finish(id).unwrap();
    println!("完成后 {:?}", tasks.items());
}
