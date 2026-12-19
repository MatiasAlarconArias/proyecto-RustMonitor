# Hoja de ruta

| Etapa | Estado | Alcance |
|---|---|---|
| 1 | Implementado | Entorno Rust 2024, Cargo y Windows |
| 2 | Parcial | Siete collectors operativos según hardware. Faltan GPU normalizada, VRAM global y actividad de discos |
| 3 | Implementado | Modelos y servicio SystemMonitor |
| 4 | Implementado | Plazos independientes con resolución de un segundo |
| 5 | Implementado | Ventana egui con CPU, RAM, modelo y capacidad dedicada por GPU. Muestreo en segundo plano y modo --console |
| 6 | Implementado | Dashboard adaptable con tarjetas, red por interfaz, sensores, capacidad y cinco procesos por CPU o RAM. GPU y VRAM globales siguen pendientes en la etapa 2 |
| 7 | Implementado | Gráficos de CPU global y RAM con egui_plot, hasta 60 muestras en 60 segundos |
| 8 | Parcial | Memoria gráfica local del monitor disponible según adaptador. Faltan CPU, RAM y uso de GPU propios |
| 9 | Pendiente | Detección del juego activo |
| 10 | Pendiente | FPS, 1% Low y frametime |
| 11 | Pendiente | Identificación de posibles cuellos de botella |
| 12 | Pendiente | Configuraciones y alertas |
| 13 | Parcial | Optimizaciones iniciales y protocolo definidos. Faltan benchmarks |
| 14 | Pendiente | Distribución del ejecutable para Windows |
| 15 | Pendiente | Overlay gaming opcional |
