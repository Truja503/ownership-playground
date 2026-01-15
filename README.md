🗡️ Rust Ownership Playground — Inventory System
Descripción

Este proyecto es un ejercicio práctico y deliberado para dominar los conceptos fundamentales de ownership y gestión de memoria en Rust, usando un sistema simple de inventarios con transferencia de ítems entre dueños.

No es un juego.
No es una app final.
Es un campo de entrenamiento para entender cómo Rust piensa.

El objetivo no fue “que funcione”, sino entender qué vive, quién es dueño, cuándo se mueve y cuándo muere.

Problema que modela

Existen múltiples inventarios (Bob, Ana, Juan).

Cada inventario posee sus ítems (ownership exclusivo).

Los ítems pueden transferirse de un inventario a otro.

No se permiten copias implícitas ni referencias compartidas peligrosas.

Todo el ciclo de vida de los ítems debe ser explícito y rastreable.

Conceptos de Rust cubiertos (intencionalmente)

Este proyecto fuerza el uso correcto de:
Ownership
- Cada Item tiene un único dueño en todo momento.
- Nunca existen dos inventarios que “posean” el mismo ítem.
Move semantics
- Los ítems se mueven (move) entre inventarios usando Vec::remove + push.
- No se copian, no se clonan, no se duplican.
Borrowing (& vs &mut)
- Uso exclusivo de referencias mutables (&mut) para modificar inventarios.
- El compilador impide accesos simultáneos inválidos.
Scopes
- Se usan bloques {} para crear ámbitos temporales.
- Se demuestra cómo objetos viven y mueren según su scope.
Trait Drop
- Implementación explícita de Drop en Item.
- Permite observar cuándo y en qué orden Rust libera memoria.
  
Se demuestra destrucción tanto por:
- salida de scope
- finalización de main

Qué NO intenta hacer este proyecto
- No usa concurrencia.
- No usa Mutex, Rc, Arc ni “trampas”.
- No es una arquitectura final.
- No optimiza rendimiento.
- No abstrae de más.
- Esto es bajo nivel, intencional y educativo.

Por qué este proyecto existe
- Porque aprender Rust sin pelear con ownership es autoengaño.
  
Este proyecto fue diseñado para:
- equivocarse, romper el código, escuchar al compilador, y entender por qué Rust no negocia con la memoria.

Estado

✔ Funcional
✔ Determinista
✔ Seguro en memoria
✔ Comprendido por quien lo escribió

Nota personal

Este proyecto fue desarrollado como parte de un proceso de aprendizaje guiado y exigente, enfocado en entender Rust desde la raíz, no en producir código “bonito”.
