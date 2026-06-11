# bgustsimulator 📊

**Servicio de Simulaciones Monte Carlo y Evaluación de Riesgos del Ecosistema BGUST.**

`bgustsimulator` es un microservicio analítico y predictivo desarrollado en Rust usando el framework **Axum**. Su propósito principal es realizar simulaciones estadísticas de Monte Carlo para estimar los costos de consumo de tokens, tasas esperadas de éxito en procesamiento de lotes de documentos y evaluar el nivel de riesgo del pipeline antes de despachar tareas a modelos grandes o entornos de producción.

---

## 🌟 Características Clave

*   **Simulación de Monte Carlo Estadística:**
    *   Genera de forma probabilística miles de iteraciones de ejecución basadas en tasas de éxito base.
    *   Simula el costo de tokens acumulado penalizando o calculando costos extras para documentos fallidos y reintentos.
*   **Estimación de Intervalos de Confianza (95% CI):**
    *   Calcula los límites inferior y superior de costo basándose en percentiles (2.5% y 97.5%) en el conjunto ordenado de iteraciones de simulación.
*   **Clasificación Dinámica de Riesgo:**
    *   Evalúa automáticamente el nivel de riesgo en `"Low"`, `"Medium"`, o `"High"` según la tasa esperada de fallos.
*   **API REST Ultrarrápida (Axum):**
    *   Endpoint `/api/v1/simulate` altamente concurrente y optimizado para responder consultas en milisegundos.

---

## 🏗️ Arquitectura y Flujo Analítico

```
             [ Cliente / Orquestador ]
                         │
                         ▼ (POST /api/v1/simulate)
               [ Router Web (Axum) ]
                         │
                         ▼
        [ Motor de Simulación Monte Carlo ]
      - Generación probabilística (rand Rng)
      - Ejecución iterativa por lotes
      - Cálculo de Percentiles y Confianza
                         │
                         ▼
              [ Evaluación de Riesgo ]
                         │
                         ▼ (JSON Response)
                   [ Respuesta ]
```

---

## 🚀 Requisitos e Instalación

### Requisitos Previos

*   [Rust](https://rustup.rs/) (Edición 2021)

### Pasos

1.  **Clonar el repositorio:**
    ```bash
    git clone https://github.com/B-GUST/bgustsimulator.git
    cd bgustsimulator
    ```

2.  **Compilar el servicio:**
    ```bash
    cargo build --release
    ```

3.  **Iniciar el servidor:**
    El servidor se levantará por defecto en `127.0.0.1:8002`.
    ```bash
    cargo run --release
    ```

---

## 📡 Referencia de API

### POST `/api/v1/simulate`

Realiza una simulación estadística.

#### Cuerpo de la Petición (Request JSON)
```json
{
  "iterations": 10000,
  "base_success_rate": 0.88,
  "token_cost_per_doc": 0.045,
  "num_docs": 500
}
```

#### Respuesta (Response JSON)
```json
{
  "expected_success_rate": 0.8802,
  "successful_docs": 440,
  "failed_docs": 60,
  "estimated_total_cost": 20.45,
  "confidence_95_cost_lower": 18.25,
  "confidence_95_cost_upper": 22.80,
  "risk_level": "Medium"
}
```

---

## 📜 Licencia

Este proyecto está bajo la licencia MIT.
