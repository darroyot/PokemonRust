use serde::Deserialize;
use std::fs::File;
use std::io::BufReader;
use std::io;
use rand::Rng;
use crate::Structs::Pokemons::{Pokemon, Jugador,Estado,Ataque};
use crossterm::{execute, terminal::{Clear, ClearType}};
use std::io::{stdout, Write};

pub fn limpiar_consola() {
    execute!(stdout(), Clear(ClearType::All)).unwrap();
}
   fn leer_pokemones_desde_json() -> Vec<Pokemon> {
    let archivo = File::open("src/Data/info.json").expect("Nada que no se ABRE");
    let lector = BufReader::new(archivo);

    let pokemones: Vec<Pokemon> = serde_json::from_reader(lector).expect("Error al parsear el JSON");
    pokemones
}
  
   fn leer_ataques_desde_json() -> Vec<Ataque> {
    let archivo = File::open("src/Data/Ataques.json").expect("Nada que no se ABRE");
    let lector = BufReader::new(archivo);

    let ataques: Vec<Ataque> = serde_json::from_reader(lector).expect("Error al parsear el JSON");
    ataques
}

pub fn eligePokemon()->Pokemon{
    
let mut pokemons:Vec<Pokemon>=leer_pokemones_desde_json();

    for poke in &pokemons{
    
    println!("-{}.{}",poke.Id, poke.Nombre);
    }

    println!("Elige un pokemon");
    let opcion:i32=introduce_numero(pokemons.len() as i32);
  
  
    for poke in &mut pokemons{
    if opcion==poke.Id as i32{
          
         
         poke.Estado=devuelve_estado();
         poke.Ataques=coleccion_ataques(poke.Tipo.to_string());

        println!("Has elegido a {}", poke.Nombre);
        mostrar_pokemon(&poke);
        return poke.clone();
        //nuevoPokemon=Some(poke.clone());

    }
   
    }
    
      panic!("No se encontró el Pokémon");

}

pub fn crear_jugador()->Jugador{

    println!("¿Como te llamas?");
    let NJugador: String=mete_texto();
    println!("Bienvenido {}",NJugador);
    return Jugador{
    Nombre:NJugador,
    Pokemon:eligePokemon(),
    Descripcion:"".to_string()
}

}

//---------------Elegir jugador y pokemons-----------------------------------
  fn introduce_numero(limite:i32)->i32{       
     let mut numero:i32;
    loop{
     println!("Utiliza su numero");
     numero=metenumero();

     if numero<= limite && numero>0{
        break;
     }else {
     println!("Numero del 1 al {}",limite); 
     }


    }
    
 
    numero
   }

  fn metenumero()->i32{
        let mut entrada = String::new();

            io::stdin()
                .read_line(&mut entrada)
                .expect("Error al leer la entrada");
       
        match entrada.trim().parse::<i32>(){
          Ok(numero)=>return numero,
          Err(_)=>{return -1}

        }

  }

  fn mete_texto()->String{
        let mut entrada = String::new();

            io::stdin()
                .read_line(&mut entrada)
                .expect("Error al leer la entrada");
       entrada
  }

  fn devuelve_estado()->Estado{
    let mut rng = rand::rng();
   return Estado{
    Ps:rng.random_range(60..=100),
    salud:100,
    Fuerza:rng.random_range(30..=100),
    Nivel:1,
    Defensa:rng.random_range(30..=100),
    };


  }
  
  fn traduce_tipo(tipo:&str )->i32{

    match tipo{
     "Normal"=> 0,
     "Planta"=> 1,
     "Fuego"=> 2,
     "Agua"=> 3,
     "Electrico"=>4, 
      _=>0



    }
  }

  fn coleccion_ataques(tipo:String)->Vec<Ataque>{  
     let mut nuevos_ataques:Vec<Ataque>=Vec::new();
     
         let mut rng = rand::rng();
         let n_ataques=rng.random_range(2..=4);

         for mut n in 0..n_ataques {
            let ataque = devuelve_ataque(traduce_tipo(&tipo));
            if !se_repite(&nuevos_ataques,&ataque){
             nuevos_ataques.push(ataque);
               
            }else{n+=1}
          }
            nuevos_ataques
        }

  fn se_repite(coleccion:&Vec<Ataque>,ataque:&Ataque)->bool{

         coleccion.iter().any(|a| a == ataque)
  }

  pub fn mostrar_pokemon(p: &Pokemon) {
    println!("+----------------+----------------------+");
    println!("| Atributo       | Valor                |");
    println!("+----------------+----------------------+");
    println!("| Nombre         | {:<20} |", p.Nombre);
    println!("| Tipo           | {:<20} |", p.Tipo);
    println!("| Nivel          | {:<20} |", p.Estado.Nivel.to_string());
    println!("| Ps             | {:<20} |", p.Estado.Ps.to_string());
    println!("| Salud          | {:<20} |",p.Estado.salud.to_string()+"%");
    println!("| Ataque         | {:<20} |", p.Estado.Fuerza);
    println!("| Defensa        | {:<20} |", p.Estado.Defensa);
    println!("+----------------+----------------------+");
}


  fn devuelve_ataque(id:i32)->Ataque{


    let mut rng = rand::rng();
    let ataques:Vec<Ataque>=leer_ataques_desde_json();
   loop{
    for atack in &ataques {
        let probabilidad=rng.random_range(0..=100);
        if probabilidad>70 && (atack.Tipo==0 || id==atack.Tipo){
        
        return atack.clone();
 
        }
  }
     }

}
//-----------------------------Batalla-----------------------------------------
pub fn lucha(Player:Jugador,Recibe:&mut Jugador){

println!("{} , es tu turno elige un ataque",Player.Nombre );

let mut x=1;

for ataque in &Player.Pokemon.Ataques{

println!("{}.{},",x,ataque.Nombre );
x+=1;
} 
println!("Elige un ataque" );


let eleccion:i32 =introduce_numero(Player.Pokemon.Ataques.len() as i32)-1;
println!("{} usó {}",Player.Pokemon.Nombre,Player.Pokemon.Ataques[eleccion as usize].Nombre );

 atacar(Player.Pokemon.Ataques[eleccion as usize].clone(),&mut Recibe.Pokemon);

}

fn atacar(atack :Ataque, pokemon:&mut Pokemon){
 let dano=atack.Potencia+(dano_tipo(atack.Tipo,traduce_tipo(&pokemon.Tipo.to_string()) )/pokemon.Estado.Defensa);
  match atack.Afecta{
   1=>{//salud
     
      let salud_en_ps=pokemon.Estado.Ps*(pokemon.Estado.salud/100);
      
      let resta=salud_en_ps-dano;
      let mut total=pokemon.Estado.Ps/(resta*100);
      if total<0{total=0}
      pokemon.Estado.salud=total;
      println!("La salud de {} bajó ",{&pokemon.Nombre} );

   },
   2=>{//defensa
    pokemon.Estado.Defensa-=(dano/10);
     println!("La defensa de {} bajó ",{&pokemon.Nombre} );
   },
   3=>{//ataque
    pokemon.Estado.Fuerza-=(dano/10);
    println!("La fuerza de {} bajó ",{&pokemon.Nombre} );
   },
   _=>{println!("El ataque no hizo nada de nada" );}
   


  }


}

fn dano_tipo(ataque:i32,defensa:i32)->i32{

  match ataque{
   0=>{//Normal
   match defensa
   {
   0=>return 15,//tipo normal
   1=>return 25,//tipo planta
   2=>return 25,//tipo fuego
   3=>return 25,//tipo agua
   4=>return 15,// tipo electrico
  _=>return 0

   }
   }
   1=>{//planta
   match defensa
   {
   0=>return 15,//tipo normal
   1=>return 10,//tipo planta
   2=>return 1,//tipo fuego
   3=>return 50,//tipo agua
   4=>return 15,// tipo electrico
  _=>return 0

   }
   }
   2=>//tipo fuego
   
   match defensa
   {
   0=>return 15,//tipo normal
   1=>return 50,//tipo planta
   2=>return 10,//tipo fuego
   3=>return 1,//tipo agua
   4=>return 15,// tipo electrico
   _=>return 0

   },
   3=>//tipo agua
   {
   match defensa
   {
   0=>return 15,//tipo normal
   1=>return 1,//tipo planta
   2=>return 50,//tipo fuego
   3=>return 10,//tipo agua
   4=>return 1,// tipo electrico
   _=>return 0

   }
  },
   4=>{//electrico
   match defensa
   {
   0=>return 15,//tipo normal 
   1=>return 15,//tipo planta
   2=>return 10,//tipo fuego
   3=>return 60,//tipo agua
   4=>return 10,// tipo electrico
   _=>return 0

   }// tipo electrico

}
_=>return 0
}
}