# Comparación reproducible

## Comparación futura durante un juego

Sin resultados de juego registrados. Usar RustMonitor en release y anotar revisión, versión de Windows, drivers, CPU, GPU, RAM, plan de energía y juego. Fijar resolución, ajustes gráficos, límite de FPS, sincronización, monitores, tasas de refresco y aplicaciones de fondo.

1. Elegir una repetición o benchmark integrado. Calentar cinco minutos y descartar la primera pasada para estabilizar temperaturas y cachés.
2. Preparar A con el juego solo, B con el Administrador de tareas visible y C con RustMonitor visible. Mantener conectado el segundo monitor en A. En B y C igualar tamaño y cadencia cuando sea posible. Registrar vista, intervalo y coste de la terminal por separado.
3. Alternar ABC, BCA y CAB durante al menos cinco rondas de 120 segundos por escenario. Repetir el mismo recorrido con el juego en primer plano. Usar la misma captura externa de tiempos de cuadro y contadores de Windows en las tres condiciones.
4. Guardar por ejecución los FPS medios (cuadros / segundos), frametime en ms (mediana, p95 y p99) y 1% Low (1000 dividido por la media en ms del 1 % de cuadros más lentos).
5. Registrar cada segundo CPU normalizada, RAM y GPU del equipo y por PID del juego y del monitor. Usar conjunto de trabajo privado en MB decimales para RAM del proceso. Para GPU agrupar carga por motor y tomar el motor más ocupado por adaptador, documentando el contador. Marcar métricas ausentes como N/D.
6. Comparar por ronda la pérdida porcentual de FPS con 100 × (A − C) / A y la equivalente para B. Reportar mediana y rango entre rondas, promedios y picos de recursos. Repetir si la variabilidad impide distinguir un impacto del 1 %. Separar resultados de consola e interfaz gráfica.

## Diagnóstico de escritorio de la etapa 6.1

Revisión b4d8c26, Windows 10.0.26300, Ryzen 7 7800X3D con 16 procesadores lógicos, RTX 5060, controlador 610.88, plan Alto rendimiento. Rust 1.100.1 y Cargo 1.100.1. Dos pantallas de 1920 × 1080. Se usaron binarios de `cargo build --release` y copias de diagnóstico en `target/perf61`, fuera de las rutas de producción.

| Serie | Qué se ejecuta |
|---|---|
| A | Binario mínimo de Rust que espera sin trabajo ni interfaz |
| B | Ejecutable real con --console y salida a NUL. Incluye formato de texto, excluye el dibujo del terminal |
| C | Ventana eframe con una etiqueta y petición de repintado cada segundo, sin SystemMonitor |
| D | Dashboard real con una muestra fija de prueba y el mismo reloj que C, sin SystemMonitor |
| E | Ejecutable real con dashboard y recolección activa |
| F | Administrador de tareas en Rendimiento → CPU |
| I | Dashboard completo con instrumentación, WGPU visible |
| G | Misma instrumentación que I con Glow visible |
| M | Misma instrumentación que I con WGPU minimizado |

Las letras de este diagnóstico son independientes de las del protocolo de juego. En D se usaron datos sintéticos solo para poblar los widgets. No se emplean como resultados. Las aplicaciones de prueba se ejecutan en serie. Las ventanas de RustMonitor se sitúan en el segundo monitor en (1960, 50), con tamaño exterior de 836 × 759 píxeles. La sonda registra el estado de minimización y comprueba la ventana bajo un punto central. Eso no certifica que toda la superficie estuviera libre de oclusiones.

Cada toma incluye 30 s de calentamiento y 120 lecturas espaciadas un segundo mediante reloj monotónico. CPU propia = 100 × incremento de tiempo de usuario más kernel del PID / (segundos transcurridos × 16). CPU del sistema = 100 × (1 − incremento inactivo / incremento de kernel más usuario), con GetSystemTimes. La granularidad de los tiempos de Windows puede producir muchos intervalos con cero. Para cargas bajas es preferible la media larga. El observador registra su propio tiempo de proceso. El coste de los proveedores de contadores en otros procesos queda fuera de ese valor.

Se consultan GetProcessMemoryInfo y PDH, relacionando Process/ID Process con Virtual Bytes y Working Set - Private. Para GPU se toma por segundo el máximo de Utilization Percentage de GPU Engine para el PID, sin sumar motores. Se registran Dedicated Usage y Shared Usage de GPU Process Memory para el mismo PID. Un contador ausente queda sin observación. Estas lecturas externas no modifican el dashboard. Véase [cómo mide Windows la GPU](https://devblogs.microsoft.com/directx/gpus-in-the-task-manager/).

Para perfilar se cronometra cada bloque de actualización con Instant, incluidos su collector y la construcción del modelo. El tiempo de ranking está incluido en procesos. La sonda mide aparte la construcción del Snapshot y las llamadas a App::ui. Estas llamadas no son presentaciones confirmadas en pantalla. El registro por stderr se realiza al terminar cada bloque. El coste de la sonda puede afectar a la serie instrumentada. Los tiempos de pared incluyen esperas y desalojo del hilo, por lo que no son porcentajes de CPU ni permiten atribuir memoria residente a cada función.
