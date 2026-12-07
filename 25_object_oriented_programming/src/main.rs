use object_oriented_programming::AveragedCollection;

fn main() {
    let mut collection = AveragedCollection::default();

    collection.add(10);
    collection.add(20);
    collection.add(30);

    println!("Average: {}", collection.average());

    collection.remove();

    println!("Average: {}", collection.average());
}
