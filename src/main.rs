use anchor_lang::prelude::*;

// This is your program's public key and it will update
// automatically when you build the project.
declare_id!("D79xQF8NsYC7pnqTeRRF6WSGCmQygjEo5Dx6Hs7e7MKb");

#[program]
pub mod edu_sol {
    use super::*;

    ///////////////// CREAR UNA MATERIA /////////////////
    /*
    Crea una materia con un vector de estudiantes vacío
    Parámetros:
        * nombre_materia -> Nombre de la materia (ej: "Matemáticas")
        * profesor -> Nombre del profesor encargado
        * porcentaje_aprobacion -> Nota mínima para aprobar (ej: 60)
    */
    pub fn crear_materia(
        ctx: Context<CrearMateria>,
        nombre_materia: String,
        profesor: String,
        porcentaje_aprobacion: u8,
    ) -> Result<()> {
        require!(
            porcentaje_aprobacion <= 100,
            Errores::PorcentajeInvalido
        );

        let owner_id = ctx.accounts.owner.key();
        msg!("Propietario de la materia: {}", owner_id);

        let estudiantes: Vec<Estudiante> = Vec::new();

        ctx.accounts.materia.set_inner(Materia {
            owner: owner_id,
            nombre_materia,
            profesor,
            porcentaje_aprobacion,
            estudiantes,
        });
        
        Ok(())
    }

    ///////////////// AGREGAR ESTUDIANTE A UNA MATERIA /////////////////
    /*
    Agrega un estudiante nuevo a la materia
    Parámetros:
        * nombre_estudiante -> Nombre del estudiante
        * carnet -> Número de identificación del estudiante
        * notas -> Vector vacío inicialmente
    */
    pub fn agregar_estudiante(
        ctx: Context<ModificarMateria>,
        nombre_estudiante: String,
        carnet: String,
    ) -> Result<()> {
        require!(
            ctx.accounts.materia.owner == ctx.accounts.owner.key(),
            Errores::NoEresElPropietario
        );

        let notas: Vec<Nota> = Vec::new();

        let estudiante = Estudiante {
            nombre: nombre_estudiante,
            carnet,
            notas,
            estado: EstadoEstudiante::Pendiente,
            promedio: 0,
        };

        for est in &ctx.accounts.materia.estudiantes {
            require!(est.carnet != estudiante.carnet, Errores::EstudianteYaExiste);
        }

        ctx.accounts.materia.estudiantes.push(estudiante);
        msg!("Estudiante agregado exitosamente!");
        
        Ok(())
    }

    ///////////////// AGREGAR NOTA A UN ESTUDIANTE /////////////////
    /*
    Registra una nota para un estudiante en una evaluación específica
    Parámetros:
        * carnet_estudiante -> Identificador del estudiante
        * nombre_evaluacion -> Nombre de la evaluación (ej: "Examen Parcial")
        * valor_nota -> Calificación obtenida (0-100)
        * porcentaje_valor -> Porcentaje que vale en la nota final
    */
    pub fn agregar_nota(
        ctx: Context<ModificarMateria>,
        carnet_estudiante: String,
        nombre_evaluacion: String,
        valor_nota: u8,
        porcentaje_valor: u8,
    ) -> Result<()> {
        require!(
            ctx.accounts.materia.owner == ctx.accounts.owner.key(),
            Errores::NoEresElPropietario
        );
        
        require!(
            valor_nota <= 100,
            Errores::NotaInvalida
        );
        
        require!(
            porcentaje_valor <= 100,
            Errores::PorcentajeInvalido
        );

        let mut suma_porcentajes = 0;
        
        let porcentaje_aprobacion = ctx.accounts.materia.porcentaje_aprobacion;
        
        let estudiante = ctx.accounts.materia.estudiantes
            .iter_mut()
            .find(|e| e.carnet == carnet_estudiante)
            .ok_or(Errores::EstudianteNoExiste)?;

        for nota in &estudiante.notas {
            suma_porcentajes += nota.porcentaje_valor;
        }

        require!(
            suma_porcentajes + porcentaje_valor <= 100,
            Errores::ExcedePorcentajeTotal
        );

        let nueva_nota = Nota {
            nombre_evaluacion,
            valor_nota,
            porcentaje_valor,
        };

        estudiante.notas.push(nueva_nota);
        estudiante.actualizar_promedio();
        estudiante.actualizar_estado(porcentaje_aprobacion);
        
        msg!("Nota agregada correctamente!");
        msg!("Promedio actual del estudiante: {}", estudiante.promedio);
        msg!("Estado: {:?}", estudiante.estado);
        
        Ok(())
    }

    ///////////////// CALCULAR PROMEDIO GENERAL DE LA MATERIA /////////////////
    /*
    Calcula y muestra el promedio general de todos los estudiantes
    */
    pub fn promedio_general_materia(ctx: Context<ModificarMateria>) -> Result<()> {
        require!(
            ctx.accounts.materia.owner == ctx.accounts.owner.key(),
            Errores::NoEresElPropietario
        );

        let estudiantes = &ctx.accounts.materia.estudiantes;
        
        if estudiantes.is_empty() {
            msg!("No hay estudiantes registrados en esta materia");
            return Ok(());
        }

        let suma_promedios: u32 = estudiantes.iter()
            .map(|e| e.promedio as u32)
            .sum();
        
        let promedio_general = suma_promedios as f32 / estudiantes.len() as f32;
        
        let aprobados = estudiantes.iter()
            .filter(|e| matches!(e.estado, EstadoEstudiante::Aprobado))
            .count();
        
        let reprobados = estudiantes.len() - aprobados;
        
        msg!("=== REPORTE GENERAL DE LA MATERIA ===");
        msg!("Materia: {}", ctx.accounts.materia.nombre_materia);
        msg!("Profesor: {}", ctx.accounts.materia.profesor);
        msg!("Nota mínima para aprobar: {}", ctx.accounts.materia.porcentaje_aprobacion);
        msg!("Promedio general del grupo: {:.2}", promedio_general);
        msg!("Estudiantes aprobados: {}", aprobados);
        msg!("Estudiantes reprobados: {}", reprobados);
        msg!("Total estudiantes: {}", estudiantes.len());
        
        Ok(())
    }

    ///////////////// LISTAR ESTUDIANTES Y SUS ESTADOS /////////////////
    /*
    Muestra la lista completa de estudiantes con sus promedios y estados
    */
    pub fn listar_estudiantes(ctx: Context<ModificarMateria>) -> Result<()> {
        require!(
            ctx.accounts.materia.owner == ctx.accounts.owner.key(),
            Errores::NoEresElPropietario
        );

        let materia = &ctx.accounts.materia;
        
        msg!("=== LISTA DE ESTUDIANTES DE {} ===", materia.nombre_materia.to_uppercase());
        msg!("Profesor: {}", materia.profesor);
        msg!("Nota mínima para aprobar: {}\n", materia.porcentaje_aprobacion);
        
        for (i, estudiante) in materia.estudiantes.iter().enumerate() {
            msg!("{}. Estudiante: {} (Carnet: {})", i + 1, estudiante.nombre, estudiante.carnet);
            msg!("   Promedio: {:.2}", estudiante.promedio);
            msg!("   Estado: {:?}", estudiante.estado);
            msg!("   Notas registradas: {}", estudiante.notas.len());
            msg!("   ---");
        }
        
        Ok(())
    }

    ///////////////// VER NOTAS DETALLADAS DE UN ESTUDIANTE /////////////////
    /*
    Muestra todas las notas y el promedio de un estudiante específico
    Parámetros:
        * carnet_estudiante -> Identificador del estudiante
    */
    pub fn ver_notas_estudiante(
        ctx: Context<ModificarMateria>,
        carnet_estudiante: String,
    ) -> Result<()> {
        require!(
            ctx.accounts.materia.owner == ctx.accounts.owner.key(),
            Errores::NoEresElPropietario
        );

        let estudiante = ctx.accounts.materia.estudiantes
            .iter()
            .find(|e| e.carnet == carnet_estudiante)
            .ok_or(Errores::EstudianteNoExiste)?;

        msg!("=== NOTAS DE {} (Carnet: {}) ===", estudiante.nombre, estudiante.carnet);
        msg!("Materia: {}", ctx.accounts.materia.nombre_materia);
        msg!("Nota mínima para aprobar: {}", ctx.accounts.materia.porcentaje_aprobacion);
        msg!("");
        
        if estudiante.notas.is_empty() {
            msg!("No hay notas registradas para este estudiante");
            return Ok(());
        }

        for nota in &estudiante.notas {
            msg!("Evaluación: {}", nota.nombre_evaluacion);
            msg!("  Nota: {} / 100", nota.valor_nota);
            msg!("  Ponderación: {}%", nota.porcentaje_valor);
            msg!("  Aporte a la nota final: {} / {} puntos", 
                nota.valor_nota as f32 * (nota.porcentaje_valor as f32 / 100.0),
                nota.porcentaje_valor);
            msg!("");
        }

        msg!("=== RESUMEN FINAL ===");
        msg!("Promedio final: {:.2} / 100", estudiante.promedio);
        msg!("Estado: {:?}", estudiante.estado);
        
        match estudiante.estado {
            EstadoEstudiante::Aprobado => msg!("✅ ESTUDIANTE APROBADO"),
            EstadoEstudiante::Reprobado => msg!("❌ ESTUDIANTE REPROBADO"),
            EstadoEstudiante::Pendiente => msg!("⏳ PENDIENTE (faltan notas por registrar)"),
        }
        
        Ok(())
    }

    ///////////////// ELIMINAR ESTUDIANTE /////////////////
    /*
    Elimina un estudiante de la materia por su carnet
    Parámetros:
        * carnet_estudiante -> Identificador del estudiante
    */
    pub fn eliminar_estudiante(
        ctx: Context<ModificarMateria>,
        carnet_estudiante: String,
    ) -> Result<()> {
        require!(
            ctx.accounts.materia.owner == ctx.accounts.owner.key(),
            Errores::NoEresElPropietario
        );

        let estudiantes = &mut ctx.accounts.materia.estudiantes;
        let posicion = estudiantes.iter()
            .position(|e| e.carnet == carnet_estudiante)
            .ok_or(Errores::EstudianteNoExiste)?;

        estudiantes.remove(posicion);
        msg!("Estudiante con carnet {} eliminado exitosamente", carnet_estudiante);
        
        Ok(())
    }

    ///////////////// MODIFICAR NOTA DE EVALUACIÓN /////////////////
    /*
    Modifica una nota específica de un estudiante
    Parámetros:
        * carnet_estudiante -> Identificador del estudiante
        * nombre_evaluacion -> Nombre de la evaluación a modificar
        * nueva_nota -> Nueva calificación
    */
    pub fn modificar_nota(
        ctx: Context<ModificarMateria>,
        carnet_estudiante: String,
        nombre_evaluacion: String,
        nueva_nota: u8,
    ) -> Result<()> {
        require!(
            ctx.accounts.materia.owner == ctx.accounts.owner.key(),
            Errores::NoEresElPropietario
        );
        
        require!(
            nueva_nota <= 100,
            Errores::NotaInvalida
        );

        let porcentaje_aprobacion = ctx.accounts.materia.porcentaje_aprobacion;
        
        let estudiante = ctx.accounts.materia.estudiantes
            .iter_mut()
            .find(|e| e.carnet == carnet_estudiante)
            .ok_or(Errores::EstudianteNoExiste)?;

        let nota = estudiante.notas
            .iter_mut()
            .find(|n| n.nombre_evaluacion == nombre_evaluacion)
            .ok_or(Errores::EvaluacionNoExiste)?;

        nota.valor_nota = nueva_nota;
        estudiante.actualizar_promedio();
        estudiante.actualizar_estado(porcentaje_aprobacion);
        
        msg!("Nota modificada exitosamente!");
        msg!("Nuevo promedio del estudiante: {:.2}", estudiante.promedio);
        msg!("Nuevo estado: {:?}", estudiante.estado);
        
        Ok(())
    }
}

// CÓDIGOS DE ERROR
#[error_code]
pub enum Errores {
    #[msg("Error: No eres el propietario de esta materia")]
    NoEresElPropietario,
    
    #[msg("Error: El estudiante no existe en esta materia")]
    EstudianteNoExiste,
    
    #[msg("Error: El estudiante ya está registrado en esta materia")]
    EstudianteYaExiste,
    
    #[msg("Error: La nota debe estar entre 0 y 100")]
    NotaInvalida,
    
    #[msg("Error: El porcentaje debe ser mayor a 0 y no superar 100")]
    PorcentajeInvalido,
    
    #[msg("Error: El total de porcentajes supera el 100%")]
    ExcedePorcentajeTotal,
    
    #[msg("Error: La evaluación no existe")]
    EvaluacionNoExiste,
    
    #[msg("Error: No hay estudiantes registrados")]
    NoHayEstudiantes,
}

// ESTADOS DEL ESTUDIANTE
#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace, PartialEq, Debug)]
pub enum EstadoEstudiante {
    Aprobado,
    Reprobado,
    Pendiente,
}

// ESTRUCTURA DE NOTA
#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace, PartialEq, Debug)]
pub struct Nota {
    #[max_len(60)]
    pub nombre_evaluacion: String,
    pub valor_nota: u8,
    pub porcentaje_valor: u8,
}

// ESTRUCTURA DE ESTUDIANTE
#[derive(AnchorSerialize, AnchorDeserialize, Clone, InitSpace, PartialEq, Debug)]
pub struct Estudiante {
    #[max_len(60)]
    pub nombre: String,
    
    #[max_len(10)]
    pub carnet: String,
    
    #[max_len(4)]
    pub notas: Vec<Nota>,
    
    pub estado: EstadoEstudiante,
    pub promedio: u8,
}

impl Estudiante {
    pub fn actualizar_promedio(&mut self) {
        let mut suma_ponderada = 0.0;
        let mut suma_porcentajes = 0;
        
        for nota in &self.notas {
            let aporte = nota.valor_nota as f32 * (nota.porcentaje_valor as f32 / 100.0);
            suma_ponderada += aporte;
            suma_porcentajes += nota.porcentaje_valor;
        }
        
        if suma_porcentajes == 0 {
            self.promedio = 0;
        } else {
            let promedio_calculado = (suma_ponderada / (suma_porcentajes as f32 / 100.0)).round();
            self.promedio = promedio_calculado as u8;
        }
    }
    
    pub fn actualizar_estado(&mut self, porcentaje_aprobacion: u8) {
        let suma_porcentajes: u8 = self.notas.iter()
            .map(|n| n.porcentaje_valor)
            .sum();
        
        if suma_porcentajes < 100 {
            self.estado = EstadoEstudiante::Pendiente;
        } else if self.promedio >= porcentaje_aprobacion {
            self.estado = EstadoEstudiante::Aprobado;
        } else {
            self.estado = EstadoEstudiante::Reprobado;
        }
    }
}

// CUENTA PRINCIPAL: MATERIA
#[account]
#[derive(InitSpace)]
pub struct Materia {
    pub owner: Pubkey,
    
    #[max_len(60)]
    pub nombre_materia: String,
    
    #[max_len(60)]
    pub profesor: String,
    
    pub porcentaje_aprobacion: u8,
    
    #[max_len(4)]
    pub estudiantes: Vec<Estudiante>,
}

// CONTEXTO PARA CREAR MATERIA
#[derive(Accounts)]
pub struct CrearMateria<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    
    #[account(
        init,
        payer = owner,
        space = 8 + 5000,
        seeds = [b"materia", owner.key().as_ref()],
        bump
    )]
    pub materia: Account<'info, Materia>,
    
    pub system_program: Program<'info, System>,
}

// CONTEXTO PARA MODIFICAR MATERIA
#[derive(Accounts)]
pub struct ModificarMateria<'info> {
    pub owner: Signer<'info>,
    
    #[account(mut)]
    pub materia: Account<'info, Materia>,
}