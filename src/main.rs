use std::io;


mod Structs{

   pub mod Pokemons; 
}


mod Data{
    pub mod Funciones;
}
use Data::Funciones::{crear_jugador,lucha,mostrar_pokemon,limpiar_consola};
  

fn main() {
//--------------------------------------
limpiar_consola();
//----------------------------------------------
let mut jugador1=crear_jugador();
let mut jugador2=crear_jugador();

lucha(jugador1,&mut jugador2);
//falta añadir la fuerza del ataque y del pokemon
mostrar_pokemon(&jugador2.Pokemon);

}
   
