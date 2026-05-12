fn main() {

    let user1 = User {
        username:String::from("james"),
        email:String::from("rada@gmail.com"),
        age:62
        
    };

    let user2  = User {
        email:String::from("user2@gmail.com"),
        username:String::from("kabwoy"),
        age:44
    };
    println!("{:#?}" , user1.is_older(&user2));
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

    fn is_older(&self , other:&User) -> bool {

        self.age > other.age

    }
    
}
