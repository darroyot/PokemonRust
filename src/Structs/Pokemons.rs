
#[derive(Debug)]
#[derive(serde::Deserialize,Clone)]
pub struct Pokemon {
   pub Nombre: String,
   pub Tipo: String,
   pub Id: u32,
   pub Descripcion: String,
    #[serde(default)]
   pub Estado:Estado,
    #[serde(default)]
   pub Ataques:Vec<Ataque>
}




#[derive(Debug)]
#[derive(serde::Deserialize,Clone)]
pub struct Estado{

 pub Ps:i32,
 pub salud:i32,
 pub Fuerza:i32,
 pub Nivel:i32,
 pub Defensa:i32,
}
#[derive(Debug)]
#[derive(serde::Deserialize,Clone,PartialEq)]
pub struct Ataque{
 pub Nombre:String,
 pub Descripcion:String,
 pub Potencia:i32,
 pub Tipo:i32,
 pub Afecta:i32,

}


#[derive(Debug)]
#[derive(Clone)]
pub struct Jugador {
   pub Nombre: String,
   pub Pokemon: Pokemon,
   pub Descripcion: String,
}


impl Default for Estado {
    fn default() -> Self {
        Estado {
            Ps: 100,
            salud: 100,
            Fuerza: 50,
            Nivel: 1,
            Defensa: 50,
        }
    }
}

impl Default for Ataque {
    fn default() -> Self {
         Ataque { 
            Nombre:"Placaje".to_string(), 
            Descripcion: "Empujon ".to_string(), 
            Potencia:10,
             Tipo: 0,
             Afecta: 1 }
    }
}
