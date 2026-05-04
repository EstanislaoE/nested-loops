fn main() {
   let mut count = 0;
   'counting_up: loop{ 
    println!("count = {count}");
    let mut remaining = 10; 

    loop{
        println!("remaining = {remaining}");
        if remaining == 9 {
            break;
        }
        if count == 2{
            break 'counting_up;
        }
        remaining -= 1; 
    } //second loop 
    count += 1;
   }//first loop
   println!("End count = {count}"); 
}
