

use std::fmt::Display;
use std::io::{self, Write};
use std::time::Instant;
use chrono::Local;


pub struct Time{
    hours:u64,
    minutes:u64,
    seconds:u64,
    millis:u32,
    
}

impl Display for Time{


    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f,"Hours:{}\nminutes:{}\nseconds:{}\nmillis:{}",self.hours,self.minutes,self.seconds,self.millis)

    }
}

impl Time{
pub fn run_timer() -> Self {
    
    let mut input = String::new();

 
    println!("Press Enter to START the timer...");

    io::stdin().read_line(&mut input).unwrap();

    let start = Instant::now();
    println!("Timer running! Press Enter to STOP...");

    input.clear();
    io::stdin().read_line(&mut input).unwrap();

    // 3. Calculate and format elapsed time
    let elapsed = start.elapsed();
    let total_secs = elapsed.as_secs();
    let hours = total_secs / 3600;
    let minutes = (total_secs % 3600) / 60;
    let seconds = total_secs % 60;
    let millis = elapsed.subsec_millis();

    Time {
        hours,
        minutes,
        seconds,
        millis,
    }
}

pub fn write_time_to_file<W:Write>(&self,mut file:W) -> io::Result<()>{
    let today = Local::now();

    let today_formatted = today.format("%d/%m/%Y");
    





    write!(file,"\nHours:{}\nminutes:{}\nseconds:{}\nmillis:{}\nDD/MM/YYYY: {}\n",self.hours,self.minutes,self.seconds,self.millis,today_formatted)?;



    Ok(())
}
}