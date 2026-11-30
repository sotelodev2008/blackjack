use rand; // Libreria random
pub const CARDS: &[char] = &[ // Las constantes publicas no son necesarias meterlas en un metodo
'\u{1F0A1}', '\u{1F0A2}', '\u{1F0A3}', '\u{1F0A4}', '\u{1F0A5}', '\u{1F0A6}', '\u{1F0A7}', '\u{1F0A8}', '\u{1F0A9}', '\u{1F0AA}', '\u{1F0AB}', '\u{1F0AD}', '\u{1F0AE}', // Picas
'\u{1F0B1}', '\u{1F0B2}', '\u{1F0B3}', '\u{1F0B4}', '\u{1F0B5}', '\u{1F0B6}', '\u{1F0B7}', '\u{1F0B8}', '\u{1F0B9}', '\u{1F0BA}', '\u{1F0BB}', '\u{1F0BD}', '\u{1F0BE}', // Corazones
'\u{1F0C1}', '\u{1F0C2}', '\u{1F0C3}', '\u{1F0C4}', '\u{1F0C5}', '\u{1F0C6}', '\u{1F0C7}', '\u{1F0C8}', '\u{1F0C9}', '\u{1F0CA}', '\u{1F0CB}', '\u{1F0CD}', '\u{1F0CE}', // Diamantes
'\u{1F0D1}', '\u{1F0D2}', '\u{1F0D3}', '\u{1F0D4}', '\u{1F0D5}', '\u{1F0D6}', '\u{1F0D7}', '\u{1F0D8}', '\u{1F0D9}', '\u{1F0DA}', '\u{1F0DB}', '\u{1F0DD}', '\u{1F0DE}', // Treboles
]; // Si pones el char junto a un & se reserva una posición de memoria para cada valor que se introduzca al array

pub static mut PLAYER: u8 = 0; // Puntos del jugador
pub static mut BOT: u8 = 0; // Puntos de la maquina
pub static mut STREAK: i16 = 0; // Racha de victorias

pub fn shuffle(deck: &mut Vec<char>) -> (char, u8) {
    let pre_lenth: u8 = deck.len() as u8; // Miramos
    let lenth: u8 = pre_lenth - 1; // La longitud real
    let card = rand::random_range(0..=lenth); // Genera un numero del 1 al numero exacto de lenth
    (deck[card as usize], card) // Devuelve los valores en forma de tupla, si no pones ; al final de una funcion se devuelve automaticamente
}
