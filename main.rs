enum Item {
    Pocion(u32),      
    Escudo(f32),      
    Espada(u32, f32), 
}

struct Inventario {
    capacidad_maxima: usize,
    items: Vec<Item>, 
}

impl Inventario {
    // Función para crear un nuevo inventario
    fn nuevo(capacidad: usize) -> Self {
        Self {
            capacidad_maxima: capacidad,
            items: Vec::new(),
        }
    }

    // Método para agregar items, retorna un Result para manejar errores
    fn agregar_item(&mut self, item: Item) -> Result<(), String> {
        if self.items.len() < self.capacidad_maxima {
            self.items.push(item);
            Ok(())
        } else {
            Err(String::from("El inventario está lleno"))
        }
    }

    fn mostrar_inventario(&self) {
        for (i, item) in self.items.iter().enumerate() {
            match item {
                Item::Pocion(hp) => println!("{}: Poción de curación (+{} HP)", i, hp),
                Item::Escudo(dur) => println!("{}: Escudo (Durabilidad: {}%)", i, dur),
                Item::Espada(dmg, peso) => println!("{}: Espada (Daño: {}, Peso: {})", i, dmg, peso),
            }
        }
    }
}

fn main() {
    let mut mi_mochila = Inventario::nuevo(3);

    // Intentamos agregar items
    let _ = mi_mochila.agregar_item(Item::Espada(50, 1.5));
    let _ = mi_mochila.agregar_item(Item::Pocion(20));
    let _ = mi_mochila.agregar_item(Item::Escudo(85.0));

    // Este fallará porque la capacidad es 3
    if let Err(e) = mi_mochila.agregar_item(Item::Pocion(10)) {
        println!("Error: {}", e);
    }

    println!("\n--- Estado de mi mochila ---");
    mi_mochila.mostrar_inventario();
}