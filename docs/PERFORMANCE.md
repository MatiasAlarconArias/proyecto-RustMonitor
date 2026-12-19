# Presupuesto experimental

| Indicador de RustMonitor | Meta |
|---|---|
| CPU media normalizada al equipo | < 0,5 % |
| RAM privada residente del proceso | < 50 MB |
| GPU media | < 1 % |
| Caída relativa de FPS medios | < 1 % |
| Actualización general | Cada segundo |

Se busca consumir menos recursos que el Administrador de tareas en condiciones comparables. Falta medirlo con el [protocolo de pruebas](BENCHMARKS.md).

El servicio reutiliza las instancias de sysinfo y la capacidad de los vectores. Se actualizan RAM sin swap y discos solo para almacenamiento. Para procesos se crea un vector temporal de referencias, se particiona con select_nth_unstable_by y se ordenan como máximo cinco entradas por ranking (CPU y RAM). Solo se copian nombres de los seleccionados. A igualdad de consumo se prioriza el PID menor.

La ventana solicita repintado al publicar una muestra y responde a eventos de ventana e interacción. Las barras son estáticas. Las curvas reutilizan buffers de puntos y tramos que se reconstruyen al aceptar una muestra. El coste de los gráficos queda por medir. El servicio conserva todos sus intervalos, incluso para recursos que solo muestra la consola. Medir por separado los dos modos y el coste del renderizador antes de sacar conclusiones.

Antes de añadir cachés, medir el coste de enumerar procesos, copiar nombres y escribir en la terminal. Conservar un solo snapshot pendiente y hasta 60 pares de porcentajes en memoria. Evitar sondeos continuos, escrituras periódicas y procesos auxiliares durante el uso normal.

## Medición preliminar de la etapa 6

Windows, Ryzen 7 7800X3D con 16 procesadores lógicos y GeForce RTX 5060. Ejecutable release, ventana abierta de 836 × 759 píxeles exteriores, sin interacción intencional durante la toma. Cinco segundos de calentamiento y unos 20 segundos por ejecución. La carga de fondo y la visibilidad efectiva de la ventana no estuvieron controladas.

| Versión | CPU media del proceso | Memoria residente media | GPU del proceso |
|---|---:|---:|---|
| Etapa 5, 6d12fff | 0,034 % | 167,6 MB | N/D |
| Etapa 6 antes del ajuste final de columnas | 0,054 % | 167,9 MB | N/D |
| Etapa 6 final | 0,049 % | 170,5 MB | N/D |

CPU medida con la diferencia de tiempos de usuario y kernel de GetProcessTimes dividida por el tiempo real y por 16. Memoria medida con WorkingSetSize de GetProcessMemoryInfo, promedio de 20 lecturas separadas por un segundo en MB decimales. Incluye páginas compartidas y supera 50 MB en ambas etapas. Para comparar con el protocolo de benchmarks falta medir el conjunto de trabajo privado. No se obtuvo una medida válida de GPU del proceso. Una ejecución por variante no permite atribuir diferencias al diseño ni demostrar impacto en juegos.

Los dos rankings comparten una consulta de procesos cada tres segundos y realizan dos selecciones parciales. También se calcula el segundo ranking en consola. El dashboard aprovecha la mayoría de las consultas, aunque el detalle lógico de CPU, la suma de motores GPU y la memoria local del proceso no se muestran directamente. Parte del coste va unido al refresco de sysinfo. No se aisló el tiempo de cada consulta. Medirlo antes de añadir perfiles de recolección.

## Cómo comparar memoria en Windows

El presupuesto de 50 MB se evalúa con **Private Working Set**, la métrica de RAM del proceso definida en el protocolo previo a esta etapa. Conservamos el Working Set completo para comparar con la etapa 6. Todos los MB de estas tablas son decimales.

| Métrica | Pregunta que responde |
|---|---|
| Working Set (WS) | ¿Cuántas páginas del proceso residen en RAM, incluidas las compartibles? |
| Private Working Set (PWS) | ¿Cuánta RAM residente es privada de este proceso en la muestra? Es la columna principal para comparar procesos. |
| WS − PWS | ¿Cuánta RAM residente es compartible, por ejemplo código de DLL? No prueba que otro proceso esté usando todas esas páginas. |
| Private Bytes | ¿Cuánta memoria comprometida es privada del proceso, residente o no? En la prueba se usa PrivateUsage. |
| Compromiso | ¿Qué almacenamiento de respaldo debe garantizar Windows? El compromiso privado es parte del compromiso del sistema. No se suma otra vez a Private Bytes ni equivale al espacio ocupado en el archivo de paginación. |
| Virtual Bytes | ¿Cuánto espacio de direcciones está en uso, incluidas reservas y asignaciones mapeadas? Reservar direcciones no consume esa cantidad de RAM física. |
| GPU dedicada y compartida | ¿Cuántos bytes atribuye WDDM al PID en cada clase de memoria gráfica? Puede haber recursos compartidos con otros procesos. La memoria compartida de GPU usa RAM del sistema y no se debe sumar al WS para estimar el total. |

El PWS puede bajar bajo presión de memoria sin que desaparezca el compromiso. Para estudiar crecimiento sostenido conviene observar también Private Bytes. Diferencias entre procesos no equivalen automáticamente a memoria recuperable al cerrar una ventana. Véanse [contadores de memoria de Windows](https://learn.microsoft.com/en-us/windows/win32/api/psapi/ns-psapi-process_memory_counters_ex2), [conjunto de trabajo](https://learn.microsoft.com/en-us/windows/win32/memory/working-set) y [espacio virtual](https://learn.microsoft.com/en-us/windows/win32/memory/virtual-address-space).

## Infraestructura gráfica

En la revisión b4d8c26, `cargo tree -e features -i eframe` muestra eframe 0.38.1 con funciones predeterminadas. Están activas wgpu, default_fonts, system_fonts, accesskit, clipboard y links, entre otras. La ruta de renderizado es eframe → egui-wgpu 0.38.1 → wgpu 30.0.2. Cargo.lock también enumera egui_glow y glow, pero no activa por sí solo ese renderizador. La prueba de Glow habilitó la función adicional en una copia del manifiesto y seleccionó explícitamente [Renderer::Glow](https://docs.rs/eframe/latest/eframe/enum.Renderer.html).

En el arranque de la sonda WGPU, CreationContext informó NVIDIA GeForce RTX 5060, Vulkan, controlador 610.88 y formato Bgra8Unorm. El código instalado de epaint 0.38.1 inicia el atlas de glifos con 32 filas y lo amplía según los caracteres usados. eframe habilita la consulta de fuentes del sistema. El renderer de egui-wgpu reserva inicialmente 1.024 vértices y 3.072 índices, unos 32 KiB entre ambos buffers. Una superficie BGRA de 820 × 720 requiere aproximadamente 2,36 MB por imagen antes de alineación. Son órdenes de magnitud de objetos concretos. No permiten atribuir el resto de la memoria a texturas, fuentes o al controlador sin trazar las asignaciones de cada capa.
