fn main() {

    let user1 = User {
        username:String::from("james"),
        email:String::from("rada@gmail.com"),
        age:32
        
    };

    let user2  = User {
        email:String::from("user2@gmail.com"),
        ..user1
    };
    println!("{:#?}" , user2.double_age());
}

#[derive(Debug)]
struct User {
    username:String,
    email:String,
    age:i32
}

impl User {

    fn double_age(&self) -> i32 {
        self.age * 2
    }
    
}
