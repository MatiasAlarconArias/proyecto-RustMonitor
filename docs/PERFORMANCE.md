# Presupuesto experimental

| Indicador de RustMonitor | Meta |
|---|---|
| CPU media normalizada al equipo | < 0,5 % |
| RAM del proceso | < 50 MB |
| GPU media | < 1 % |
| Caída relativa de FPS medios | < 1 % |
| Actualización general | Cada segundo |

Se busca consumir menos recursos que el Administrador de tareas en condiciones comparables. Falta medirlo con el [protocolo de pruebas](BENCHMARKS.md).

El servicio reutiliza las instancias de sysinfo y la capacidad de los vectores. Se actualizan RAM sin swap y discos solo para almacenamiento. Para procesos se crea un vector temporal de referencias, se particiona con select_nth_unstable_by y se ordenan como máximo cinco entradas. Solo se copian nombres de los seleccionados. A igualdad de consumo se prioriza el PID menor.

La ventana solicita repintado al publicar una muestra y responde a eventos de ventana e interacción. Las barras son estáticas y no hay historial. El servicio conserva todos sus intervalos, incluso para recursos que solo muestra la consola. Medir por separado los dos modos y el coste del renderizador antes de sacar conclusiones.

Antes de añadir cachés, medir el coste de enumerar procesos, copiar nombres y escribir en la terminal. Mantener una sola muestra hasta necesitar históricos. Evitar sondeos continuos, escrituras periódicas y procesos auxiliares durante el uso normal.
