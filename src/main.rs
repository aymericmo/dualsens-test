use dualsense_controller::{button::Button, DualSense};
use std::thread;
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Recherche de la DualSense...");
    let mut controller = DualSense::run()?;
    println!("Manette connectée !");

    // Passe la barre lumineuse en vert pour confirmer la connexion
    controller.set_led_color(0, 255, 0);
    // let mut etat_triangle = false ;

    loop {
        // Lit l'état actuel des boutons
        controller.update_input();

        //let etat_triangle = controller.is_button_down(Button::Triangle);

        if controller.is_button_down(Button::Triangle) {
            // etat_triangle = controller.is_button_down(Button::Triangle);
            controller.set_led_color(155, 0, 0);
            controller.set_rumble_right(155, 0);
        }
        else {
            // etat_triangle = false ;
            controller.set_led_color(0, 155, 0);
            controller.set_rumble_right(0, 0);
        }









      //  if controller.is_button_down(Button::Triangle) {
        //    controller.set_rumble_right(15, 0);
            // controller.set_led_color(255, 0, 0);

        //}

        // Pause de 16 ms (~60 vérifications par seconde) pour ne pas saturer le CPU
        thread::sleep(Duration::from_millis(16));
    }
}

