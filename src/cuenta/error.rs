use std::fmt;
#[derive(Debug)]
pub enum ErrorCuenta {
    CantidadNoValida,
    SaldoInsuficiente,
    LimiteRetiradas,
}

impl fmt::Display for ErrorCuenta {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ErrorCuenta::CantidadNoValida => write!(f, "La cantidad debe ser mayor que 0"),
            ErrorCuenta::SaldoInsuficiente => write!(f, "Saldo insuficiente"),
            ErrorCuenta::LimiteRetiradas => write!(f,"Has alcanzado el límite de retiradas permitidas"),
        }
    }
}

pub fn validar_cantidad(cantidad: f64) -> Result<(), ErrorCuenta> {
    if cantidad > 0.0 {
        Ok(())
    } else {
        Err(ErrorCuenta::CantidadNoValida)
    }
}
