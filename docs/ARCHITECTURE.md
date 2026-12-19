# Flujo de datos

Los módulos de `src/collectors` consultan sysinfo. Los tipos de `src/models/metrics.rs` guardan valores propios, sin referencias a procesos o adaptadores que pueden desaparecer al refrescar. `SystemMonitor` en `src/services/monitor.rs` es dueño de las instancias y de una sola muestra acumulada.

`main` duerme hasta `next_update()`, llama a `update(&mut self)` e imprime el préstamo `&SystemMetrics`. Rust impide modificar el monitor mientras se siga usando ese préstamo. La consulta es síncrona. Cada recurso mantiene su último valor entre lecturas.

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

## Interfaz prevista

Mover el servicio a un único hilo de muestreo y compartir la última muestra propia con la interfaz mediante un intercambio acotado. Pedir repintado al llegar datos o por interacción. Evitar esperas y animaciones continuas en el hilo gráfico.

En el segundo monitor, usar una ventana oscura, compacta y redimensionable con cifras grandes de CPU, GPU global, RAM, VRAM y temperaturas. Debajo, mostrar procesos, consumo propio y gráficos simples con historial limitado. Incluir FPS y frametime cuando exista una fuente validada.
