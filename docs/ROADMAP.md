# Hoja de ruta

## Prioridades para el segundo monitor

La etapa 7 está completa. El hilo de recolección publica una muestra y solicita el repintado. La interfaz registra cada lectura nueva una sola vez y reutiliza los puntos al dibujar. Las pruebas cubren capacidad, caducidad, marcas de tiempo duplicadas, RAM inválida y cortes por lecturas o ciclos perdidos.

Los siguientes pasos refinan las etapas 2, 5 y 6. Abordar uno por vez, reutilizando los collectors, modelos, servicios e interfaz actuales.

1. Implementadas las [cuatro secciones](../README.md#dashboard-previsto) sobre un fondo continuo gris pizarra, controles nativos y distribución adaptable. La ventana ya no consulta ni muestra red y discos. Ambos collectors siguen activos en consola.
2. Completado. RAM muestra uso, disponibilidad, total e histórico. El Top 5 por RAM agrupa procesos emparentados del mismo ejecutable antes de ordenar y muestra nombre, cantidad de procesos agrupados, memoria, porcentaje de la RAM total y barras relativas al mayor consumo. CPU conserva su ranking por proceso.
3. CPU muestra uso global y por procesador lógico, recuentos físicos y lógicos y frecuencia media. Faltan fuentes fiables para la frecuencia máxima y la potencia.
4. NVML integrado para NVIDIA GeForce RTX 5060. Investigar APIs para AMD Ryzen 7 7800X3D. Verificar unidades, disponibilidad, coste y alcance por dispositivo o proceso. La suma de motores y la memoria local del proceso no representan el uso global de GPU y VRAM.
5. Gráfico de uso de GPU implementado por adaptador. Gráficos de temperatura implementados para ambos componentes. Falta validar la lectura de temperatura del Ryzen 7 7800X3D en este equipo. La ventana oculta métricas ausentes y gráficos vacíos. La consola conserva N/D.

Mantener el renderizado bajo demanda y las [metas de consumo](PERFORMANCE.md) en cada paso. Aplazar los benchmarks exhaustivos hasta completar las cuatro secciones. Juego activo, FPS, diagnóstico, alertas y overlay quedan para una revisión posterior, al igual que las ampliaciones de red y discos.

## Estado de las 15 etapas originales

La numeración conserva el historial del proyecto. El orden de trabajo actual se indica arriba.

| Etapa | Estado | Alcance |
|---|---|---|
| 1 | Implementado | Entorno Rust 2024, Cargo y Windows |
| 2 | Parcial | Siete collectors operativos según hardware. Uso y VRAM globales mediante NVML en NVIDIA. Pendientes otras fuentes |
| 3 | Implementado | Modelos y servicio SystemMonitor |
| 4 | Implementado | Plazos independientes con resolución de un segundo |
| 5 | Implementado | Ventana egui con CPU, RAM, modelo y capacidad dedicada por GPU. Muestreo en segundo plano y modo --console |
| 6 | Implementado | Dashboard adaptable con fondo continuo gris pizarra, sensores y cinco procesos por CPU o aplicaciones por RAM. Lecturas NVIDIA según disponibilidad |
| 7 | Implementado | Gráficos de uso de CPU, RAM y GPU por adaptador y de temperatura de CPU y GPU con egui_plot, hasta 60 muestras en 60 segundos |
| 8 | Parcial | Memoria gráfica local del monitor disponible según adaptador. Faltan CPU, RAM y uso de GPU propios |
| 9 | Pendiente | Detección del juego activo |
| 10 | Pendiente | FPS, 1% Low y frametime |
| 11 | Pendiente | Identificación de posibles cuellos de botella |
| 12 | Pendiente | Configuraciones y alertas |
| 13 | Parcial | Optimizaciones iniciales y protocolo definidos. Faltan benchmarks |
| 14 | Pendiente | Distribución del ejecutable para Windows |
| 15 | Pendiente | Overlay gaming opcional |
