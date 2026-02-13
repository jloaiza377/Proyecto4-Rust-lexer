## Manual de Usuario

## Metacompilador Pest
**Pest** es un generador de analizadores sintácticos (metacompiladores) para el lenguaje Rust que utiliza gramáticas de expresiones de análisis ****(PEG)**. A diferencia de los generadores tradicionales, Pest destaca por su enfoque en la seguridad, legibilidad y la generación de gramáticas no ambiguas.
Conceptos Fundamentales
Archivos .pest: La gramática se define en un archivo independiente con extensión .pest. Esto permite una separación clara entre las reglas del lenguaje y la implementación lógica en Rust.
Reglas (Rules): Son las unidades básicas de la gramática. Se definen mediante identificadores seguidos de {} que contienen la expresión lógica.
Operadores de Composición:
~ ************(Secuencia)**: Indica que un elemento debe ser seguido inmediatamente por otro.
| **(Elección)**: Permite definir alternativas para una regla.
* **y** +: Indican repetición (cero o más, y una o más veces respectivamente).
Reglas Silenciosas (_): Se utilizan para elementos que deben ser reconocidos pero no capturados en el árbol de tokens final, como los espacios en blanco (WHITESPACE = _{ ... }).
## Flujo de Trabajo
****Definición**: Se establecen las reglas léxicas en el archivo de gramática.
**Derivación**: En Rust, se utiliza la macro #[derive(Parser)] para generar automáticamente el código del analizador basado en el archivo .pest.
**Parsing**: Se invoca el método parse(), el cual devuelve una estructura de "pares" que representan los tokens encontrados en la entrada.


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


## **Proceso de Creación, Instalación y Versión**
Este es el resumen del flujo de trabajo profesional que has seguido para tu proyecto:

**Entorno de Desarrollo**: Se instaló Rust 1.93.1 y se configuraron las Build Tools de Visual Studio (C++) para proveer el linker (link.exe) necesario para generar ejecutables en Windows.

**Configuración de Proyecto**: Se utilizó Cargo para gestionar dependencias (pest y pest_derive) y se configuró VS Code con la extensión rust-analyzer para asistencia en tiempo real.

**Desarrollo del Lexer**: Se definió la gramática en grammar.pest y se programó el motor en main.rs para recorrer el árbol de tokens y presentarlos visualmente en la terminal.

**Control de Versiones**: Se utilizó Git para rastrear los cambios. Se creó un archivo .gitignore para asegurar que el repositorio sea ligero, excluyendo la pesada carpeta /target de compilación.