use std::io::{self, Write};
use std::process::exit; // Importamos exit para salir
use std::thread::sleep; // Importamos sleep para que el hilo trabajando en el codigo se detenga momentaneamente
use std::time::Duration; // Importamos la unidad Duración
mod cards;

fn main() {
    print!("\x1B[2J\x1B[1;1H"); // Limpia la pantalla
    let banner = "
    ........................................................................
    .#####...##.......####....####...##..##..######...####....####...##..##.
    .##..##..##......##..##..##..##..##.##.......##..##..##..##..##..##.##..
    .#####...##......######..##......####........##..######..##......####...
    .##..##..##......##..##..##..##..##.##...##..##..##..##..##..##..##.##..
    .#####...######..##..##...####...##..##...####...##..##...####...##..##.
    ........................................................................
    "; // El banner del prorgama, es visible cada vez que se abre el programa
    let mut players = String::new(); // Numero de jugadores
    println!("¿Numero de jugadores? (1/2)");
    let mut ases: u8 = 0; // Cantidad de ases que han salido
    loop {
        io::stdout().flush().unwrap();
        io::stdin().read_line(&mut players).expect("Error Desconocido");
        if players.contains("1") || players.contains("2") {
            players = players.trim().to_string(); // Elimino los espacios
            if players == "1" {
                println!("Has seleccionado jugar solo, un bot te acopañara en el sentimiento");
                break;
            }
            else if players == "2" {
                println!("Jugaras con tu rival de carne y hueso, pues...");
                break;
            }
            else {
                println!("Elije una opción correcta");
                players.clear();
                continue;
            }
        }
        else {
            println!("Elije una opción correcta");
            players.clear(); // Borramos el contenido de la variable para evitar bucles infinitos
            continue;
        }
    }
    print!("\x1B[2J\x1B[1;1H"); // Limpia la pantalla
    loop { // Funciona igual que un while true
        let mut deck: Vec<char> = vec![]; // Creamos la variable vacia para evitar errores
        let mut player_cards: Vec<char> = vec![];
        let mut bot_cards: Vec<char> = vec![];
        refill(&mut deck, &mut player_cards, &mut bot_cards, &players, true); // Les mando prestado deck
        println!("{}\n", banner); // Mostramos el banner
        unsafe {
            let streak = cards::STREAK;
            println!("Racha actual: {:?}\n\n\n", streak);
            for _ in 1..=2 { // El _ le dice a rust que ignore ese valor, de esta manera evito crear una variable innecesaria
                let (card, index) = cards::shuffle(&mut deck);
                player_cards.push(card);
                if matches!(card, '\u{1F0A1}' | '\u{1F0B1}' | '\u{1F0C1}' | '\u{1F0D1}') {
                    println!("Te ha salido un AS = {}", card); // {:?} activa el modo depuración y lo muestra como lo veria el programador
                }
                points(&raw mut cards::PLAYER, &mut ases, card); // raw mut envia una direccion de memoria con permiso de escritura
                delete(&mut deck, index);
            }
            let player = cards::PLAYER;
            println!("Estas son tus cartas {:?} = {}", player_cards, player);
        }
        loop {
            unsafe {
                let mut player: u8 = cards::PLAYER; // Le pasamos el valor a una variable para evitar fallos
                if player == 21{
                    println!("Tienes 21 puntos exactos");
                    break;
                }
                else if !(player >= 21) {
                    println!("Quieres continuar? (s/n)");
                    io::stdout().flush().unwrap();
                    let mut opcion = String::new(); // Definimos opción como un str
                    io::stdin().read_line(&mut opcion).expect("Error Desconocido"); // le pedimos una opción al usuario y la guardamos en opción
                    if opcion.trim() == "s" {
                        let (card, index) = cards::shuffle(&mut deck);
                        player_cards.push(card);
                        points(&raw mut cards::PLAYER, &mut ases, card);
                        delete(&mut deck, index);
                        player = cards::PLAYER;
                        println!("Estas son tus cartas {:?} = {}", player_cards, player);
                    }
                    else if opcion.trim() == "n" {
                        break;
                    }
                    else {
                        println!("Opcion Incorrecta");
                        continue;
                    }
                }
                else {
                    points(&raw mut cards::PLAYER, &mut ases, 'z');
                    if cards::PLAYER > 21 {
                        println!("Has superado los 21 puntos, tienes {}", player);
                        break;
                    }
                    continue;
                }
            }
        }
        ases = 0;
        println!("\n\n\nTurno del BOT");
        for _ in 1..=2 { // El bot saca sus 2 primeras cartas
            let (card, index) = cards::shuffle(&mut deck);
            if matches!(card, '\u{1F0A1}' | '\u{1F0B1}' | '\u{1F0C1}' | '\u{1F0D1}') {
                if players == "1" {
                    println!("Al bot le ha salido un AS: {}", card);
                }
                else {
                    println!("Te ha salido un AS {}", card);
                }
            }
            bot_cards.push(card);
            points(&raw mut cards::BOT, &mut ases, card);
            delete(&mut deck, index);
        }
        loop {
            unsafe {
                let mut bot = cards::BOT;
                if players == "1" {
                    println!("El bot tiene estas cartas {:?} = {}", bot_cards, bot);
                    sleep(Duration::from_secs(1)); // Espera un segundo
                    if !(bot >= 21 || bot > cards::PLAYER || cards::PLAYER > 21) { // El operador or (|) se ejecuta antes que las comparaciones, por eso es necesario poner las condiciones entre parentesis
                        let (card, index) = cards::shuffle(&mut deck);
                        println!("La carta que le ha salido al bot es: {}", card);
                        bot_cards.push(card);
                        sleep(Duration::from_secs(1));
                        points(&raw mut cards::BOT, &mut ases, card);
                        delete(&mut deck, index);
                    }
                    else {
                        if ases == 0 {
                            break;
                        }
                        if cards::BOT >= 21 && ases >= 1 {
                        points(&raw mut cards::BOT, &mut ases, 'z');
                        }
                    break;
                    }
                }
                else {
                    if bot == 21{
                        println!("Tienes 21 puntos exactos");
                        break;
                    }
                    else if !(bot >= 21 || bot > cards::PLAYER) {
                        println!("Estas son tus cartas, quieres continuar {:?} = {}", bot_cards, bot);
                        println!("Quieres continuar? (s/n)");
                        io::stdout().flush().unwrap();
                        let mut opcion = String::new(); // Definimos opción como un str
                        io::stdin().read_line(&mut opcion).expect("Error Desconocido"); // le pedimos una opción al usuario y la guardamos en opción
                        if opcion.trim() == "s" {
                            let (card, index) = cards::shuffle(&mut deck);
                            bot_cards.push(card);
                            points(&raw mut cards::BOT, &mut ases, card);
                            delete(&mut deck, index);
                            bot = cards::BOT;
                            println!("Estas son tus cartas {:?} = {}", bot_cards, bot);
                        }
                        else if opcion.trim() == "n" {
                            break;
                        }
                        else {
                            println!("Opcion Incorrecta");
                            continue;
                        }
                    }
                    else {
                        points(&raw mut cards::BOT, &mut ases, 'z');
                        if cards::BOT >= 21 {
                            println!("Has superado los 21 puntos, tienes {}", bot);
                            break;
                        }
                    }
                }
            }
        }
        refill(&mut deck, &mut player_cards, &mut bot_cards, &players, false);
    }
}

fn refill(deck: &mut Vec<char>, player_cards: &mut Vec<char>, bot_cards: &mut Vec<char>, players: &String, first_refill: bool) { // Recibe una referencia mutable (&mut) sin tomar propiedad; hay que desreferenciar (*) para sobrescribir el vector original
    *deck = cards::CARDS.to_vec(); // Convierto las cartas en un vector para eliminar las cartas ya salidas
    if !first_refill {
        unsafe { // Un bloque que te deja hacer cosas inseguras como modificar variables estatica mutables
            if !player_cards.is_empty() && !bot_cards.is_empty() {
                let player = cards::PLAYER;
                let bot = cards::BOT;
                sleep(Duration::from_secs(1));
                if players == "1" {
                    println!("\nEs hora de mostrar los resultados de la ronda:\nJugador: {:?} = {}\nBot: {:?} = {}", player_cards, player, bot_cards, bot);
                }
                else {
                    println!("\nEs hora de mostrar los resultados de la ronda:\nJugador 1: {:?} = {}\nJugador 2: {:?} = {}", player_cards, player, bot_cards, bot);
                }
                sleep(Duration::from_secs(1));
            }
            if cards::PLAYER <= 21 && (cards::PLAYER > cards::BOT || cards::BOT > 21) {
                if cards::STREAK > 0 {
                    cards::STREAK += 1;
                }
                else {
                    cards::STREAK = 1;
                }
                if players == "1" {
                    println!("\nEl ganador de la ronda es el Jugador");
                }
                else {
                    println!("\nEl ganador de la ronda es el Jugador 1");
                }
            }
            else if cards::BOT <= 21 && (cards::BOT > cards::PLAYER || cards::PLAYER > 21) {
                if cards::STREAK <= 0 {
                    cards::STREAK -= 1;
                }
                else {
                    cards::STREAK = -1;
                }
                if players == "1" {
                    println!("\nEl ganador de la ronda es el Bot")
                }
                else {
                    println!("\nEl ganador de la ronda es el Jugador 2")
                }
            }
            else {
                println!("\nHa ocurrido un empate");
            }
            if cards::STREAK != 0 || !first_refill {
                loop {
                    if players == "1" {
                        println!("\n¿Quieres continuar jugando? (s/n)");
                    }
                    else {
                        println!("\n¿Quereis continuar jugando? (s/n)");
                    }
                    let mut opcion = String::new();
                    io::stdout().flush().unwrap();
                    io::stdin().read_line(&mut opcion).expect("Error desconocido");
                    if opcion.trim() == "s" {
                        break;
                    }
                    else if opcion.trim() == "n" {
                        exit(0);
                    }
                    else {
                        println!("Elija una opción correcta");
                    }
                }
            }
            cards::PLAYER = 0;
            cards::BOT = 0;
        }
    }
}

fn points(who: *mut u8, ases: *mut u8, card: char) -> Option<bool> { // Recibe un puntero que contiene una dirección de memoria
    unsafe {
        //let mut pts: u8;
        if matches!(card, '\u{1F0A1}' | '\u{1F0B1}' | '\u{1F0C1}' | '\u{1F0D1}' | 'z') { // Coprueba si la carta es un as, si es z comprueba si tienes un as
            if *who <= 21 && card != 'z' {
                if *who <= 11 {
                    *who += 11;
                    *ases += 1;
                    println!("El AS sera tratado como un 11");
                    None
                }
                else {
                    *who += 1;
                    println!("El AS sera tratado como un 1");
                    None
                }
            }
            else if *who > 21 && *ases >= 1 {
                *who -= 10;
                *ases -= 1;
                println!("Se ha convertido el valor del AS en 1");
                None
            }
            else {
                Some(true)
            }
        }
        else if matches!(card, '\u{1F0A2}' | '\u{1F0B2}' | '\u{1F0C2}' | '\u{1F0D2}') { // Coprueba si la carta es un 2
            *who += 2;
            None
        }
        else if matches!(card, '\u{1F0A3}' | '\u{1F0B3}' | '\u{1F0C3}' | '\u{1F0D3}') { // Coprueba si la carta es un 3
            *who += 3;
            None
        }
        else if matches!(card, '\u{1F0A4}' | '\u{1F0B4}' | '\u{1F0C4}' | '\u{1F0D4}') { // Coprueba si la carta es un 4
            *who += 4;
            None
        }
        else if matches!(card, '\u{1F0A5}' | '\u{1F0B5}' | '\u{1F0C5}' | '\u{1F0D5}') { // Coprueba si la carta es un 5
            *who += 5;
            None
        }
        else if matches!(card, '\u{1F0A6}' | '\u{1F0B6}' | '\u{1F0C6}' | '\u{1F0D6}') { // Coprueba si la carta es un 6
            *who += 6;
            None
        }
        else if matches!(card, '\u{1F0A7}' | '\u{1F0B7}' | '\u{1F0C7}' | '\u{1F0D7}') { // Coprueba si la carta es un 7
            *who += 7;
            None
        }
        else if matches!(card, '\u{1F0A8}' | '\u{1F0B8}' | '\u{1F0C8}' | '\u{1F0D8}') { // Coprueba si la carta es un 8
            *who += 8;
            None
        }
        else if matches!(card, '\u{1F0A9}' | '\u{1F0B9}' | '\u{1F0C9}' | '\u{1F0D9}') { // Coprueba si la carta es un 9
            *who += 9;
            None
        }
        else if matches!(card, '\u{1F0AA}' | '\u{1F0BA}' | '\u{1F0CA}' | '\u{1F0DA}' | '\u{1F0AB}' | '\u{1F0BB}' | '\u{1F0CB}' | '\u{1F0DB}' | '\u{1F0AD}' | '\u{1F0BD}' | '\u{1F0CD}' | '\u{1F0DD}' | '\u{1F0AE}' | '\u{1F0BE}' | '\u{1F0CE}' | '\u{1F0DE}') {
            *who += 10;
            None
        } // Comprueba si el numero es 10 o una figura
        else {
            Some(false)
        }
    }
}

fn delete(deck: &mut Vec<char>, index: u8) {
    deck.remove(index as usize); // Elimino la carta recien sacada de la baraja
}
