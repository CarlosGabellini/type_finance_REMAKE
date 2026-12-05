//Here is the some codes thats could be util for us;

/// Function that rounds a `f64` value to 2 decimal places.
pub fn arredondamento_2dig(valor: f64) -> f64 {
    (valor * 100_0_f64).round() / 100.0_f64
}