use std::io;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut input = String::new();

    for arg in args.iter().skip(1) {
        input.push_str(arg);
        input.push(' ');
    }
    let width = input.len() + 4;

    println!(
    r#"       {}
      /{}\
      |  {}  |
      \{}/
         \
          \
           \"#,
    "_".repeat(width),
    " ".repeat(width),
    input,
    "_".repeat(width)
    );

    println!(r#"
                          AAAAAAAA                                 
                      AA              AAAA                         
                    A                     AA                       
                  A                          AA                    
                      AAAAA     AAAAAAAAAA    AA                   
               AA AAAAAA     AAAAAA   AAAA      AA                 
              A                                  AA                
              A                                   AA               
             AA                                    AA              
             AA             AAAAAAAAAA              AA             
             AA  AA   AAAAAA   AAAAAA AAAA           A             
             AA     A       A   AAAA     AA          A             
              A   AA        AA         AAA           A             
              AA    AAAAAA   AAAAAAAAAAAA            A             
               AA     AAAA A    AAAAAA               A             
                AA                                  AA             
                 A   AAA                            A              
            A AA AAA    AAA                 AAA A  AA              
                   AAAA     AAAAAAAAAAAAAAAAAAAA  AA  AAAA         
                 A   AAAAA                       AA  AAA   A       
          A           AAAAAAAAAAAAAAAAAAAA     AAA  AAA            
         AA  AA  A       AAAAAAAAAA           AAA  AAA     AA      
           AAAAAAA          AAAAAAA      AAAAAA    AA      AA      
                                 AAAAAAAAAAA       AAAAAAA AA      
                                                         AA        
                                                                   
                      AAAAAAAA                                     
                      AAAA  AAA     AAAAAAAA                       
                       A   AAA      AA    A                        
                      AA     A      A                              
                 AAAAA        AA      AAAAAAA                      
                A         AAAAAA  AA         A                     
               AAA      AAAAA     A          A                     
                                             A                     
                                             "#);
}
