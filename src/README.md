# Lexer para Lenguaje L (Mini-Rust)

## Proceso de Creación
1. **Configuración**: Se instaló el entorno de Rust 1.93.1 y las herramientas de compilación de C++ para Windows.
2. **Gramática**: Se definieron las reglas léxicas en `grammar.pest` usando la sintaxis PEG.
3. **Implementación**: Se programó la lógica en `main.rs` para recorrer los "pares" de tokens generados por Pest.

## Pasos para Ejecución
1. Abrir la carpeta del proyecto en la terminal.
2. Ejecutar el comando `cargo run`.
3. El Lexer imprimirá automáticamente los tokens detectados en el código de prueba.


## Descripción deL Lenguaje L 
Para esta asignación, el lenguaje $L$ se define como un Subconjunto Aritmético de Rust (Mini-Rust).
1. **Propósito**: Realizar declaraciones de variables y operaciones de suma simple.
2. **Palabras Reservadas**: let para declarar y mut para indicar mutabilidad opcional.
3. **Sintaxis de Asignación**:Utiliza el operador =seguido de una expresión aritmética que finaliza obligatoriamente con ;.
4. **Alfabeto**: Soporta identificadores alfanuméricos y números enteros positivos.