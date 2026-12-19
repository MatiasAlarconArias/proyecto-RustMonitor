# Comparación reproducible

Sin resultados registrados. Usar RustMonitor en release y anotar revisión, versión de Windows, drivers, CPU, GPU, RAM, plan de energía y juego. Fijar resolución, ajustes gráficos, límite de FPS, sincronización, monitores, tasas de refresco y aplicaciones de fondo.

1. Elegir una repetición o benchmark integrado. Calentar cinco minutos y descartar la primera pasada para estabilizar temperaturas y cachés.
2. Preparar A con el juego solo, B con el Administrador de tareas visible y C con RustMonitor visible. Mantener conectado el segundo monitor en A. En B y C igualar tamaño y cadencia cuando sea posible. Registrar vista, intervalo y coste de la terminal por separado.
3. Alternar ABC, BCA y CAB durante al menos cinco rondas de 120 segundos por escenario. Repetir el mismo recorrido con el juego en primer plano. Usar la misma captura externa de tiempos de cuadro y contadores de Windows en las tres condiciones.
4. Guardar por ejecución los FPS medios (cuadros / segundos), frametime en ms (mediana, p95 y p99) y 1% Low (1000 dividido por la media en ms del 1 % de cuadros más lentos).
5. Registrar cada segundo CPU normalizada, RAM y GPU del equipo y por PID del juego y del monitor. Usar conjunto de trabajo privado en MB decimales para RAM del proceso. Para GPU agrupar carga por motor y tomar el motor más ocupado por adaptador, documentando el contador. Marcar métricas ausentes como N/D.
6. Comparar por ronda la pérdida porcentual de FPS con 100 × (A − C) / A y la equivalente para B. Reportar mediana y rango entre rondas, promedios y picos de recursos. Repetir si la variabilidad impide distinguir un impacto del 1 %. Separar resultados de consola y futura interfaz.
