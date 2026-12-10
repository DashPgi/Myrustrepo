fn main()
{
'first_loop : loop{
    println!("1");
    loop{
        println!("2");
        loop{
            println!("3");
            break 'first_loop
            }
        }
        
    }
}