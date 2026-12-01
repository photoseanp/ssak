use dialoguer::Input;
use std::f64::consts::PI;

const DEFAULT_DIAMETER_MM: f64 = 14.0;

/// Запрашивает число (допускается запятая как десятичный разделитель).
/// Возвращает None, если пользователь ввёл q или ввод прерван.
fn read_number(prompt: &str, default: Option<f64>) -> Option<f64> {
    loop {
        let mut input = Input::<String>::new().with_prompt(prompt);
        if let Some(d) = default {
            input = input.default(d.to_string());
        }
        let text = input.interact_text().ok()?;
        let text = text.trim();
        if text.eq_ignore_ascii_case("q") {
            return None;
        }
        match text.replace(',', ".").parse::<f64>() {
            Ok(v) if v.is_finite() => return Some(v),
            _ => println!(
                "Не удалось распознать число: \"{}\". Повторите ввод или введите q для отмены.",
                text
            ),
        }
    }
}

/// Объём цилиндра [м³] по диаметру и высоте в миллиметрах.
fn cylinder_volume_m3(diameter_mm: f64, height_mm: f64) -> f64 {
    let d_m = diameter_mm * 1e-3;
    let h_m = height_mm * 1e-3;
    PI * d_m * d_m / 4.0 * h_m
}

/// Насыпная плотность [г/м³]: масса засыпки (масса тары после засыпки минус
/// до засыпки, в граммах), делённая на объём цилиндра.
/// Возвращает None при неположительной массе засыпки, диаметре или высоте.
fn bulk_density_g_m3(
    tare_before_g: f64,
    tare_after_g: f64,
    diameter_mm: f64,
    height_mm: f64,
) -> Option<f64> {
    let mass_g = tare_after_g - tare_before_g;
    if mass_g <= 0.0 || diameter_mm <= 0.0 || height_mm <= 0.0 {
        return None;
    }
    Some(mass_g / cylinder_volume_m3(diameter_mm, height_mm))
}

pub fn run() {
    println!("Калькулятор насыпной плотности цилиндра");
    println!("------------------------------------");
    println!("Для отмены на любом шаге введите q.");
    println!();

    let tare_before = match read_number("Масса тары до засыпки (г)", None) {
        Some(v) => v,
        None => {
            println!("Отменено. Возврат в главное меню.");
            return;
        }
    };

    let tare_after = match read_number("Масса тары после засыпки (г)", None) {
        Some(v) => v,
        None => {
            println!("Отменено. Возврат в главное меню.");
            return;
        }
    };

    if tare_after <= tare_before {
        println!("Масса тары после засыпки должна быть больше массы до засыпки. Отменено.");
        return;
    }

    let diameter_mm = match read_number("Диаметр цилиндра (мм)", Some(DEFAULT_DIAMETER_MM)) {
        Some(v) => v,
        None => {
            println!("Отменено. Возврат в главное меню.");
            return;
        }
    };

    let height_mm = match read_number("Высота цилиндра (мм)", None) {
        Some(v) => v,
        None => {
            println!("Отменено. Возврат в главное меню.");
            return;
        }
    };

    let density = match bulk_density_g_m3(tare_before, tare_after, diameter_mm, height_mm) {
        Some(v) => v,
        None => {
            println!("Диаметр и высота должны быть больше нуля. Отменено.");
            return;
        }
    };

    let mass_g = tare_after - tare_before;
    let volume_m3 = cylinder_volume_m3(diameter_mm, height_mm);

    println!();
    println!("Масса засыпки: {:.4} г", mass_g);
    println!(
        "Объём цилиндра: {:.4e} м³ ({:.4} см³)",
        volume_m3,
        volume_m3 * 1e6
    );
    println!("Насыпная плотность: {:.0} г/м³", density);
    println!("(это {:.4} г/см³)", density / 1e6);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn volume_of_10mm_by_100mm_cylinder() {
        let expected = PI / 4.0 * 1e-4 * 0.1;
        assert!((cylinder_volume_m3(10.0, 100.0) - expected).abs() < 1e-15);
    }

    #[test]
    fn density_for_5g_in_10mm_by_100mm_cylinder() {
        let expected = 5.0 / (PI / 4.0 * 1e-4 * 0.1);
        let got = bulk_density_g_m3(10.0, 15.0, 10.0, 100.0).unwrap();
        assert!((got - expected).abs() < 1e-6);
    }

    #[test]
    fn density_rejects_non_positive_fill_mass() {
        assert!(bulk_density_g_m3(15.0, 15.0, 14.0, 50.0).is_none());
        assert!(bulk_density_g_m3(15.0, 10.0, 14.0, 50.0).is_none());
    }

    #[test]
    fn density_rejects_non_positive_dimensions() {
        assert!(bulk_density_g_m3(10.0, 15.0, 0.0, 50.0).is_none());
        assert!(bulk_density_g_m3(10.0, 15.0, 14.0, -1.0).is_none());
    }
}
