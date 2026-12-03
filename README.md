# Blackjack

Blackjack para terminal hecho en Rust.

Tiene dos modos de juego:
- 1 (Contra la máquina): Juegas contra un bot que decide cuándo pedir carta.
- 2 (2 jugadores): Dos personas jugando por turnos en el mismo teclado.

---

## Índice

1. [Requisitos](#1-requisitos)
2. [Estructura](#2-estructura)
3. [La baraja](#3-la-baraja)
4. [Funciones](#4-funciones)
   - [`shuffle`](#shuffle)
   - [`delete`](#delete)
   - [`points`](#points)
   - [`refill`](#refill)
   - [`main`](#main)
5. [Cómo va la partida](#5-cómo-va-la-partida)
6. [Reglas](#6-reglas)
7. [El As](#7-el-as)
8. [Glosario](#8-glosario)

---

## 1. Requisitos

- Rust reciente. Uso de `&raw mut`, que necesita **1.82** o más; con menos no compila.
- El crate `rand` en **0.9 o superior**, porque `random_range` no existe en 0.8.
- Una fuente de terminal que dibuje los símbolos de baraja. Si no, se ven cuadros.

    cargo run --release

---

## 2. Estructura

    blackjack/
    ├── Cargo.toml
    └── src/
        ├── main.rs     # entrada, bucle de juego, reparto, puntos
        └── cards.rs    # baraja, marcadores y shuffle

`cards.rs` guarda los datos y `main.rs` la lógica. Los marcadores `PLAYER`, `BOT`
y `STREAK` son estáticos mutables y se tocan desde bloques `unsafe` con
`&raw mut`.

---

## 3. La baraja

`CARDS` es un `&[char]` con las **52 cartas**: del `\u{1F0A1}` al `\u{1F0AE}` las
picas, del `\u{1F0B1}` al `\u{1F0BE}` los corazones, del `\u{1F0C1}` al
`\u{1F0CE}` los diamantes y del `\u{1F0D1}` al `\u{1F0DE}` los tréboles.

Cada palo va del As al rey y se saltan los caballos (`…AC`, `…BC`, `…CC`, `…DC`),
así que quedan 13 por palo.

---

## 4. Funciones

### `cards::shuffle`

    pub fn shuffle(deck: &mut Vec<char>) -> (char, u8)

Coge la baraja prestada, calcula `len - 1` y saca un número en `1..=len-1`.
Devuelve la tupla `(carta, índice)`. No borra nada, de eso se encarga `delete`.
Si la baraja se queda vacía, `len - 1` revienta.

### `delete`

    fn delete(deck: &mut Vec<char>, index: u8)

Hace `deck.remove(index as usize)` para que la carta no vuelva a salir. El índice
sale siempre del `shuffle` de justo antes, así que las dos llamadas van juntas.

### `points`

    fn points(who: *mut u8, ases: *mut u8, card: char) -> Option<bool>

Recibe un puntero al marcador, un puntero al contador de ases y la carta.
Compara la carta con `matches!` por rango y suma su valor por el puntero.

El As es el único caso con lógica: si el marcador va por ≤ 11 suma `11` e
incrementa el contador de ases; si no, suma `1`. Avisa por pantalla de lo que
hace. La carta `'z'` es un valor centinela: no suma, solo sirve para que, cuando
el marcador pasa de 21 y hay al menos un as contado como 11, reste `10` y
decremente el contador (es decir, rebaja un As de 11 a 1).

Devuelve `None` cuando ha aplicado la carta, `Some(true)` si le llega un As que no
puede procesar y `Some(false)` para una carta desconocida. El llamador ignora el
retorno.

### `refill`

    fn refill(deck, player_cards, bot_cards, players: &String, first_refill: bool)

Hace cuatro cosas a la vez:

1. Recarga la baraja con `CARDS.to_vec()`.
2. Si `first_refill` es `false`, muestra los resultados, decide quién gana, toca
   `STREAK`, pregunta si seguimos (o sale con `exit(0)`) y pone `PLAYER` y `BOT`
   a 0.
3. Cambia los textos según el modo (`Jugador`/`Bot` o `Jugador 1`/`Jugador 2`).
4. Con `first_refill` a `true` solo recarga y no hace nada más.

### `main`

Pide el modo, limpia la pantalla y entra en un `loop` sin condición de salida.
Cada vuelta reparte, deja jugar los turnos y le pasa el cierre de ronda a
`refill`. La única forma de salir es responder `n`, que llama a `exit(0)`.
También declara el contador `ases`, que se pone a 0 antes del turno del bot.

---

## 5. Cómo va la partida

    inicio
      └─ limpiar pantalla, mostrar banner
      └─ pedir jugadores (bucle hasta "1" o "2")
      └─ loop de ronda
           ├─ vectores nuevos de deck / player_cards / bot_cards
           ├─ refill(..., true)
           ├─ mostrar banner y racha
           ├─ repartir 2 cartas al jugador
           ├─ turno del jugador: s/n hasta plantarse, llegar a 21 o pasarse
           ├─ ases = 0
           ├─ "Turno del BOT" y 2 cartas al rival
           ├─ turno del rival
           │    ├─ bot: se planta si tiene 21 o más, si va por delante del jugador
           │    │       o si el jugador se ha pasado; si se pasa con un as de 11,
           │    │       lo rebaja a 1 y vuelve a decidir; en otro caso roba
           │    └─ jugador 2: s/n hasta plantarse, llegar a 21 o pasarse
           └─ refill(..., false)
                ├─ enseñar manos y puntos
                ├─ decidir ganador o empate y tocar STREAK
                ├─ preguntar si seguimos
                └─ PLAYER = 0, BOT = 0

El bot imprime sus cartas y espera un segundo entre acciones para que se vea el
turno.

---

## 6. Reglas

- El As vale 1 u 11, automático en ambos lados según el total y el contador de
  ases. Del 2 al 9 su valor, y 10/J/Q/K valen 10.
- El turno acaba al plantarse, al llegar a 21 o al pasarse.
- Ganas si `PLAYER <= 21` y (`PLAYER > BOT` o `BOT > 21`). Pierdes si `BOT <= 21`
  y (`BOT > PLAYER` o `PLAYER > 21`). El resto es empate.
- La racha sube si ganas y baja si pierdes. El empate no la mueve.

---

## 7. El As

El As no se pregunta: se cuenta como `11` mientras el marcador no pase de 11 y
como `1` en cuanto pase de ahí. Cada vez que se suma un `11` se incrementa el
contador `ases`.

Cuando el marcador se pasa de 21 y el contador tiene al menos un as, se llama a
`points` con `'z'`: resta `10` y decrementa el contador, o sea, convierte ese As
en `1`. Esto lo hacen tanto el jugador como el bot.

Ojo con el contador: `ases` es una sola variable global para las dos manos y solo
se reinicia justo antes del turno del bot, no al empezar el turno del jugador. En
la primera ronda no importa porque arranca en 0, pero a partir de la segunda el
turno del jugador hereda el contador que dejó el bot en la ronda anterior.

---

## 8. Glosario

| Sufijo | Palo |
|--------|------|
| `A…` | picas |
| `B…` | corazones |
| `C…` | diamantes |
| `D…` | tréboles |

Dentro de cada palo: `1` As, `2`–`9` su valor, `A` el diez, `B` la jota, `D` la
reina y `E` el rey. El `C` (caballo) no lo uso.
