Aquí tienes un README claro y directo para tu proyecto:

---

# 📘 EduSol - Sistema de Gestión de Materias en Solana

## 🧠 ¿Qué es este proyecto?

**EduSol** es un programa desarrollado en **Solana usando Rust + Anchor** que permite gestionar materias académicas en la blockchain.

Permite:

* Crear materias
* Registrar estudiantes
* Gestionar notas
* Calcular promedios
* Determinar si un estudiante aprueba o reprueba

Todo de forma descentralizada y segura.

---

## 🎯 ¿Para qué sirve?

Este proyecto simula un sistema académico donde un profesor (owner) puede:

* Administrar una materia
* Registrar estudiantes
* Evaluar su rendimiento
* Obtener reportes automáticos

---

## ⚙️ ¿Cómo funciona?

### 🔹 1. Crear Materia

```rust
crear_materia(nombre_materia, profesor, porcentaje_aprobacion)
```

* Inicializa una cuenta `Materia`
* Define:

  * Nombre de la materia
  * Profesor
  * Nota mínima para aprobar
* Empieza con lista vacía de estudiantes

---

### 🔹 2. Agregar Estudiante

```rust
agregar_estudiante(nombre_estudiante, carnet)
```

* Añade un estudiante a la materia
* Inicializa:

  * Notas vacías
  * Promedio en 0
  * Estado en `Pendiente`
* Valida que no exista duplicado

---

### 🔹 3. Agregar Nota

```rust
agregar_nota(carnet, nombre_evaluacion, valor_nota, porcentaje)
```

* Registra una evaluación para un estudiante
* Valida:

  * Nota ≤ 100
  * Porcentaje ≤ 100
  * Total de porcentajes ≤ 100
* Actualiza automáticamente:

  * Promedio
  * Estado (Aprobado / Reprobado / Pendiente)

---

### 🔹 4. Promedio General de la Materia

```rust
promedio_general_materia()
```

* Calcula:

  * Promedio global del curso
  * Cantidad de aprobados y reprobados
* Muestra estadísticas completas

---

### 🔹 5. Listar Estudiantes

```rust
listar_estudiantes()
```

* Muestra todos los estudiantes con:

  * Promedio
  * Estado
  * Cantidad de notas

---

### 🔹 6. Ver Notas de un Estudiante

```rust
ver_notas_estudiante(carnet)
```

* Detalle completo de evaluaciones:

  * Nota
  * Porcentaje
  * Aporte
* Muestra resultado final

---

### 🔹 7. Eliminar Estudiante

```rust
eliminar_estudiante(carnet)
```

* Remueve un estudiante de la materia

---

### 🔹 8. Modificar Nota

```rust
modificar_nota(carnet, evaluacion, nueva_nota)
```

* Permite actualizar una calificación
* Recalcula:

  * Promedio
  * Estado

---

## 🧩 Estructuras principales

### 📌 Materia

* owner (profesor)
* nombre
* porcentaje_aprobación
* lista de estudiantes

### 📌 Estudiante

* nombre
* carnet
* notas (máx 4)
* promedio
* estado

### 📌 Nota

* nombre evaluación
* valor
* porcentaje

---