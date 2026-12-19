# Presupuesto experimental

| Indicador de RustMonitor | Meta |
|---|---|
| CPU media normalizada al equipo | < 0,5 % |
| RAM del proceso | < 50 MB |
| GPU media | < 1 % |
| Caída relativa de FPS medios | < 1 % |
| Actualización general | Cada segundo |

Se busca consumir menos recursos que el Administrador de tareas en condiciones comparables. Falta medirlo con el [protocolo de pruebas](BENCHMARKS.md).

El servicio reutiliza las instancias de sysinfo y la capacidad de los vectores. Se actualizan RAM sin swap y discos solo para almacenamiento. Para procesos se crea un vector temporal de referencias, se particiona con select_nth_unstable_by y se ordenan como máximo cinco entradas por ranking (CPU y RAM). Solo se copian nombres de los seleccionados. A igualdad de consumo se prioriza el PID menor.

La ventana solicita repintado al publicar una muestra y responde a eventos de ventana e interacción. Las barras son estáticas y no hay historial. El servicio conserva todos sus intervalos, incluso para recursos que solo muestra la consola. Medir por separado los dos modos y el coste del renderizador antes de sacar conclusiones.

Antes de añadir cachés, medir el coste de enumerar procesos, copiar nombres y escribir en la terminal. Mantener una sola muestra hasta necesitar históricos. Evitar sondeos continuos, escrituras periódicas y procesos auxiliares durante el uso normal.

## Medición preliminar de la etapa 6

Windows, Ryzen 7 7800X3D con 16 procesadores lógicos y GeForce RTX 5060. Ejecutable release, ventana abierta de 836 × 759 píxeles exteriores, sin interacción intencional durante la toma. Cinco segundos de calentamiento y unos 20 segundos por ejecución. La carga de fondo y la visibilidad efectiva de la ventana no estuvieron controladas.

| Versión | CPU media del proceso | Memoria residente media | GPU del proceso |
|---|---:|---:|---|
| Etapa 5, 6d12fff | 0,034 % | 167,6 MB | N/D |
| Etapa 6 antes del ajuste final de columnas | 0,054 % | 167,9 MB | N/D |
| Etapa 6 final | 0,049 % | 170,5 MB | N/D |

CPU medida con la diferencia de tiempos de usuario y kernel de GetProcessTimes dividida por el tiempo real y por 16. Memoria medida con WorkingSetSize de GetProcessMemoryInfo, promedio de 20 lecturas separadas por un segundo en MB decimales. Incluye páginas compartidas y supera 50 MB en ambas etapas. Para comparar con el protocolo de benchmarks falta medir el conjunto de trabajo privado. No se obtuvo una medida válida de GPU del proceso. Una ejecución por variante no permite atribuir diferencias al diseño ni demostrar impacto en juegos.

Los dos rankings comparten una consulta de procesos cada tres segundos y realizan dos selecciones parciales. También se calcula el segundo ranking en consola. El dashboard aprovecha la mayoría de las consultas, aunque el detalle lógico de CPU, la suma de motores GPU y la memoria local del proceso no se muestran directamente. Parte del coste va unido al refresco de sysinfo. No se aisló el tiempo de cada consulta. Medirlo antes de añadir perfiles de recolección.
