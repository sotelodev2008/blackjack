# Blackjack

Blackjack para la terminal hecho en Rust.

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
7. [Lo del As](#7-lo-del-as)
8. [Glosario](#8-glosario)

---

## 1. Requisitos

- Rust reciente. Uso de `&raw mut`, que necesita **1.82** o más; con menos no compila.
- El crate `rand` en **0.9 o superior**, porque `random_range` no existe en 0.8.
- Una fuente de terminal que dibuje los símbolos de baraja. Si no, se ven cuadros.

```bash
cargo run --release
```

---

## 2. Estructura

```
blackjack/
├── Cargo.toml
└── src/
    ├── main.rs     # entrada, bucle de juego, reparto, puntos
    └── cards.rs    # baraja, marcadores y shuffle
```

`cards.rs` guarda los datos y `main.rs` la lógica.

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

```rust
pub fn shuffle(deck: &mut Vec<char>) -> (char, u8)
```

Coge la baraja prestada, calcula `len - 1` y saca un número en `1..=len-1`.
Devuelve la tupla `(carta, índice)`. No borra nada, de eso se encarga `delete`.
Si la baraja se queda vacía, `len - 1` revienta.

### `delete`

```rust
fn delete(deck: &mut Vec<char>, index: u8)
```

Hace `deck.remove(index as usize)` para que la carta no vuelva a salir. El índice
sale siempre del `shuffle` de justo antes, así que las dos llamadas van juntas.

### `points`

```rust
fn points(who: *mut u8, card: char, bot: bool)
```

Recibe un puntero al marcador, la carta y si es el bot. Compara la carta con
`matches!` por rango y suma su valor. Si es un As y es el jugador, pregunta si
quiere `1` o `11`; si es el bot, decide solo (`11` cuando va por ≤ 10 y `1` si
no) y lo dice por pantalla. Modifica el marcador por el puntero y escribe en
stdout.

### `refill`

```rust
fn refill(deck, player_cards, bot_cards, players: &String, first_refill: bool)
```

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

---

## 5. Cómo va la partida

```
inicio
  └─ limpiar pantalla, mostrar banner
  └─ pedir jugadores (bucle hasta "1" o "2")
  └─ loop de ronda
       ├─ vectores nuevos de deck / player_cards / bot_cards
       ├─ refill(..., true)
       ├─ mostrar banner y racha
       ├─ repartir 2 cartas al jugador
       ├─ turno del jugador: s/n hasta plantarse o llegar a 21
       ├─ "Turno del BOT" y 2 cartas al rival
       ├─ turno del rival (el bot solo pide, o juega el humano 2)
       └─ refill(..., false)
            ├─ enseñar manos y puntos
            ├─ decidir ganador o empate y tocar STREAK
            ├─ preguntar si seguimos
            └─ PLAYER = 0, BOT = 0
```

---

## 6. Reglas

- El As vale 1 u 11, a elección del humano y automático en el bot. Del 2 al 9 su
  valor, y 10/J/Q/K valen 10.
- El turno acaba al plantarse, al llegar a 21 o al pasarse.
- Ganas si `PLAYER <= 21` y (`PLAYER > BOT` o `BOT > 21`). Pierdes si `BOT <= 21`
  y (`BOT > PLAYER` o `PLAYER > 21`). El resto es empate.
- La racha sube si ganas y baja si pierdes. El empate no la mueve.

---

## 7. El valor del As

El valor del As se elige en el momento y **ya no se puede cambiar**. `points` lo
suma directo al marcador y no guarda nada para poder volver atrás, así que si
tienes 15 y eliges 11 te plantas en 26 y pierdes la ronda sin poder corregirlo.

El bot tampoco se libra: usa `11` con tal de ir por ≤ 10 y se pasa igual cuando
recibe otro As más adelante. Lo suyo sería sumar siempre 11 y restar 10 por cada
As mientras el total pase de 21, en vez de preguntar.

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
