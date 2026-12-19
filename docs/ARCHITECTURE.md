# Flujo de datos

Los módulos de `src/collectors` consultan sysinfo. Los tipos de `src/models/metrics.rs` guardan valores propios, sin referencias a procesos o adaptadores que pueden desaparecer al refrescar. `SystemMonitor` en `src/services/monitor.rs` es dueño de las instancias y de una sola muestra acumulada.

En modo `--console`, el hilo principal duerme hasta `next_update()`, llama a `update(&mut self)` e imprime el préstamo `&SystemMetrics`. Rust impide modificar el monitor mientras se siga usando ese préstamo. La consulta es síncrona. Cada recurso mantiene su último valor entre lecturas.

| Intervalo | Lectura |
|---|---|
| Inicio | Marca, fabricante, arquitectura, núcleos físicos y procesadores lógicos |
| 1 s | CPU global y lógica, RAM, GPU y memoria gráfica, red |
| 2 s | Frecuencias en MHz y temperaturas en °C |
| 3 s | Procesos por CPU y su RAM |
| 30 s | Capacidad ocupada y total por volumen |

Los plazos usan Instant y Duration. El despertar sigue el reloj de CPU porque los demás periodos son múltiplos de un segundo. Para periodos fraccionarios habría que despertar al primer vencimiento y separar el reloj de impresión. Si hay retrasos se omiten ciclos perdidos. CPU, procesos, GPU y red toman una lectura inicial de referencia. El segundo de CPU supera el mínimo de 200 ms de sysinfo 0.40.5 en Windows.

## Interpretación en Windows

- CPU global expresa la carga del equipo. En procesos, 100 % equivale a un procesador lógico. Para seguir RustMonitor, consultar su PID con `std::process::id()` en la misma tabla aunque quede fuera de los cinco primeros.
- GPU conserva cada adaptador. En el código de sysinfo 0.40.5 (`src/windows/gpu.rs`), usage suma contadores PDH de motores por LUID. Puede superar 100 %. Queda pendiente un indicador global normalizado.
- total_memory corresponde a DedicatedVideoMemory. used_memory consulta [CurrentUsage de DXGI](https://learn.microsoft.com/en-us/windows/win32/api/dxgi1_4/ns-dxgi1_4-dxgi_query_video_memory_info) en el segmento local del proceso actual. La VRAM ocupada por todo el equipo sigue pendiente.
- Los bytes se dividen por 2³⁰ para obtener GiB. La capacidad de disco no mide actividad de E/S. En red se dividen los bytes de cada interfaz por los segundos reales entre actualizaciones.
- Option representa campos ausentes. Una lista vacía se presenta como N/D. Los sensores sin lectura se omiten. Si falla la inicialización de una fuente opcional, queda desactivada hasta reiniciar.

## Interfaz nativa

Por defecto, `src/ui/app.rs` inicia eframe en el hilo principal. Un único hilo de muestreo crea y conserva SystemMonitor. El préstamo de SystemMetrics termina en ese hilo. `Snapshot` en `dashboard.rs` incluye la CPU global, frecuencia media de los procesadores lógicos si todas las lecturas son positivas, RAM, adaptadores, rankings, red, volúmenes y sensores. El nombre de CPU y las listas de actualización lenta se comparten con Arc. El servicio sustituye las listas cuando vencen sus plazos y la interfaz conserva la versión anterior hasta recibir otra muestra. Copia los nombres de las GPU para que sigan siendo válidos después de refrescar sysinfo.

El cierre `move` transfiere al hilo sus valores propios. Rust exige `Send` para mover valores entre hilos y `Sync` para compartir referencias desde varios hilos. `Arc` comparte la propiedad del buzón. `Mutex` sincroniza el acceso a un solo `Option<(Instant, Snapshot)>`. El recolector marca el inicio de cada actualización con Instant y usa try_lock durante el muestreo. Si el buzón está ocupado descarta ese ciclo. Solo espera el bloqueo para comunicar un error de inicialización. Cada publicación sustituye la anterior y solicita un repintado después de soltar el bloqueo. La ventana usa `try_lock` y `take` para mover la muestra disponible. Si el buzón está ocupado, sigue mostrando la última lectura.

El canal de cierre permite esperar con `recv_timeout` hasta el próximo plazo del servicio. Al destruir la aplicación se descarta el emisor y se interrumpe la espera. Si hay una consulta en curso, termina antes de salir. Tras retornar de `run_native`, `join` espera la finalización del hilo.

## Historial de la ventana

App toma la muestra y libera el buzón antes de procesarla. CPU y RAM comparten el mismo plazo de un segundo. History usa un VecDeque reservado para 60 pares de porcentajes opcionales. Descarta marcas repetidas o anteriores, retira del frente las entradas de más de 60 segundos y libera una posición antes de insertar si está lleno. El porcentaje de RAM se calcula con los GiB sin redondear.

Charts conserva los puntos con tiempos relativos a la última muestra aceptada. Una lectura ausente corta solo su curva. Una separación de al menos dos segundos corta ambas. egui_plot recibe segmentos prestados y dibuja los valores aislados como puntos. Al redimensionar se reutilizan los mismos datos. La consola no crea historial.

## Dashboard

La vista usa dos columnas desde 680 puntos de ancho útil y una debajo de ese umbral. theme.rs centraliza colores y tarjetas. process_table.rs divide el porcentaje bruto de cada proceso por la cantidad de procesadores lógicos. En una CPU de 16 hilos, 100 % en consola equivale a 6,25 % en el dashboard. El selector solo cambia qué lista se presenta. Cada ranking se calcula sobre todos los procesos en la misma actualización.

La red conserva cada interfaz por separado. Los sensores mantienen su etiqueta original y se muestra N/D si no hay lecturas. La GPU y la VRAM muestran N/D en uso global hasta contar con fuentes válidas. La capacidad dedicada se presenta por adaptador.
