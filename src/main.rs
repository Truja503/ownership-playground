fn main() {
    let bob = &mut Inventory {
        items: vec![
            Item {
                name: String::from("Sword"),
            },
            Item {
                name: String::from("Shield"),
            },
        ],
    };

    let ana = &mut Inventory {
        items: vec![
            Item {
                name: String::from("Rock"),
            },
            Item {
                name: String::from("Food"),
            },
        ],
    };

    let juan = &mut Inventory {
        items: vec![
            Item {
                name: String::from("Potion"),
            },
            Item {
                name: String::from("Stick"),
            },
        ],
    };
    {
        let temp_inventory = &mut Inventory {
            items: vec![Item {
                name: String::from("TemporaryItem"),
            }],
        };

        println!("Dentro del scope temporal");
    }
    //print quantity of elements for bob's inventory

    println!("Juan items: {}", juan.items.len());
    //No es necesario hacer tantas llamadas, pero para ver el funcionamiento y tracking de los items lo haremos así
    {
        print_historial(bob, ana, juan);
        move_inventory(bob, ana, "Sword");
    }
    {
        print_historial(bob, ana, juan);
        move_inventory(juan, ana, "Stick");
    }
    {
        print_historial(bob, ana, juan);
        move_inventory(ana, bob, "Food");
    }
    {
        print_historial(bob, ana, juan);
        move_inventory(ana, juan, "Rock");
    }
    {
        print_historial(bob, ana, juan);
        move_inventory(bob, juan, "Shield");
    }
    {
        print_historial(bob, ana, juan);
        move_inventory(juan, bob, "Potion");
    }


    // ← AQUÍ MUERE TemporaryItem
}
//create an struct for "items"
#[allow(dead_code)]
struct Item {
    name: String,
}

//create an struct for "inventory"
struct Inventory {
    items: Vec<Item>,
}

#[allow(dead_code)]
fn move_inventory(send: &mut Inventory, received: &mut Inventory, item_name: &str) {
    let inventory_send = send;
    let inventory_received = received;

    if let Some(index) = inventory_send
        .items
        .iter()
        .position(|i| i.name == item_name)
    {
        // 2. Lo extraemos (remove saca el objeto y mueve los demás para cerrar el hueco)
        let extracted_item = inventory_send.items.remove(index);

        // 3. Lo metemos en el destino
        inventory_received.items.push(extracted_item);

        println!("Successfully moved: {}", item_name);
    } else {
        // 4. El mensaje de "no encontrado" va fuera del bucle
        println!(
            "Error: Item '{}' not found in sender's inventory",
            item_name
        );
    }
}

#[allow(dead_code)]
fn print_inventory(inventory: &mut Inventory) {
    for item in inventory.items.iter() {
        println!("Item: {}", item.name);
    }
}

fn print_historial(bob: &mut Inventory, ana: &mut Inventory, juan: &mut Inventory) {
    println!("-----------------------------------");
    println!("The items are: ");
    println!("Bob's inventory: ");
    print_inventory(bob);
    println!("Ana's inventory: ");
    print_inventory(ana);
    println!("Juan's inventory: ");
    print_inventory(juan);
    println!("-----------------------------------");
}

impl Drop for Item {
    fn drop(&mut self) {
        println!("💀 Item destruido: {}", self.name);
    }
}
