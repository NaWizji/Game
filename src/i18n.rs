use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    #[default]
    En,
    Pl,
    Ru,
    Es,
}

impl Lang {
    pub fn code(&self) -> &'static str {
        match self {
            Lang::Pl => "pl",
            Lang::En => "en",
            Lang::Ru => "ru",
            Lang::Es => "es",
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Lang::Pl => "Polski",
            Lang::En => "English",
            Lang::Ru => "Русский",
            Lang::Es => "Español",
        }
    }

    pub fn next(&self) -> Lang {
        match self {
            Lang::Pl => Lang::En,
            Lang::En => Lang::Ru,
            Lang::Ru => Lang::Es,
            Lang::Es => Lang::Pl,
        }
    }
}

pub struct I18n {
    pub lang: Lang,
    strings: HashMap<&'static str, HashMap<&'static str, &'static str>>,
}

impl I18n {
    pub fn new(lang: Lang) -> Self {
        let mut strings = HashMap::new();

        macro_rules! add {
            ($key:expr, $pl:expr, $en:expr, $ru:expr, $es:expr) => {
                let mut m = HashMap::new();
                m.insert("pl", $pl);
                m.insert("en", $en);
                m.insert("ru", $ru);
                m.insert("es", $es);
                strings.insert($key, m);
            };
        }

        add!("title", "NEON CAVERN", "NEON CAVERN", "НЕОННАЯ ПЕЩЕРА", "CAVERNA NEÓN");
        add!("play", "GRAJ", "PLAY", "ИГРАТЬ", "JUGAR");
        add!("language", "JĘZYK", "LANGUAGE", "ЯЗЫК", "IDIOMA");
        add!("options", "OPCJE", "OPTIONS", "НАСТРОЙКИ", "OPCIONES");
        add!("support", "♥ WESPRZYJ", "♥ SUPPORT", "♥ ПОДДЕРЖКА", "♥ APOYAR");
        add!("quit", "WYJDŹ", "QUIT", "ВЫХОД", "SALIR");
        add!("resume", "WZNÓW", "RESUME", "ПРОДОЛЖИТЬ", "REANUDAR");
        add!("restart", "URUCHOM PONOWNIE", "RESTART", "ПЕРЕЗАПУСК", "REINICIAR");
        add!("main_menu", "GŁÓWNE MENU", "MAIN MENU", "ГЛАВНОЕ МЕНЮ", "MENÚ PRINCIPAL");
        add!("volume", "GŁOŚNOŚĆ", "VOLUME", "ГРОМКОСТЬ", "VOLUMEN");
        add!("screen_shake", "TRZASNIĘCIE EKRANU", "SCREEN SHAKE", "ТРЯСЕНИЕ ЭКРАНА", "SACUDIDA DE PANTALLA");
        add!("back", "WSTECZ", "BACK", "НАЗАД", "ATRÁS");
        add!("paused", "PAUZA", "PAUSED", "ПАУЗА", "PAUSA");
        add!("game_over", "KONIEC GRY", "GAME OVER", "КОНЕЦ ИГРЫ", "FIN DEL JUEGO");
        add!("victory", "ZWYCIĘSTWO", "VICTORY", "ПОБЕДА", "VICTORIA");
        add!("final_score", "KOŃCOWY WYNIK", "FINAL SCORE", "ИТОГОВЫЙ СЧЁТ", "PUNTUACIÓN FINAL");
        add!("wave_reached", "DOTARŁEŚ DO FALY", "WAVE REACHED", "ВОЛНА ДОСТИГНУТА", "OLA ALCANZADA");
        add!("new_high_score", "NOWY REKORD!", "NEW HIGH SCORE!", "НОВЫЙ РЕКОРД!", "¡NUEVO RÉCORD!");
        add!("play_again", "GRAJ PONOWNIE", "PLAY AGAIN", "ИГРАТЬ СНОВА", "JUGAR DE NUEVO");
        add!("level_up", "AWANS!", "LEVEL UP!", "ПОВЫШЕНИЕ УРОВНЯ!", "¡SUBIR DE NIVEL!");
        add!("choose_upgrade", "WYBIERZ ULEPSZENIE:", "CHOOSE AN UPGRADE:", "ВЫБЕРИТЕ УЛУЧШЕНИЕ:", "ELIGE UNA MEJORA:");
        add!("blade_damage", "OBRAŻENIA OSTRZA", "BLADE DAMAGE", "УРОН КЛИНКА", "DAÑO DE HOJA");
        add!("attack_speed", "PRĘDKOŚĆ ATAKU", "ATTACK SPEED", "СКОРОСТЬ АТАКИ", "VELOCIDAD DE ATAQUE");
        add!("dash_cooldown", "ODNAWIANIE DASZU", "DASH COOLDOWN", "ПЕРЕЗАРЯДКА РЫВКА", "ENFRIAMIENTO DE DASH");
        add!("max_hp", "MAKS. HP", "MAX HP", "МАКС. ЖИЗНИ", "VIDA MÁX.");
        add!("move_speed", "PRĘDKOŚĆ RUCHU", "MOVE SPEED", "СКОРОСТЬ ДВИЖЕНИЯ", "VELOCIDAD DE MOVIMIENTO");
        add!("magnet_range", "ZASIĘG MAGNESU", "MAGNET RANGE", "ДАЛЬНОСТЬ МАГНИТА", "ALCANCE DEL IMÁN");
        add!("wave", "FALA", "WAVE", "ВОЛНА", "OLA");
        add!("score", "WYNIK", "SCORE", "СЧЁТ", "PUNTUACIÓN");
        add!("high_score", "REKORD", "HIGH SCORE", "РЕКОРД", "RÉCORD");
        add!("hp", "HP", "HP", "ЖИЗНИ", "VIDA");
        add!("dash", "DASH", "DASH", "РЫВОК", "DASH");
        add!("multiplier", "MNOŻNIK", "MULTIPLIER", "МНОЖИТЕЛЬ", "MULTIPLICADOR");
        add!("blade", "OSTRZE", "BLADE", "КЛИНОК", "HOJA");
        add!("time", "CZAS", "TIME", "ВРЕМЯ", "TIEMPO");
        add!("enemies", "WRÓGI", "ENEMIES", "ВРАГИ", "ENEMIGOS");
        add!("enemies_remaining", "WRÓGÓW POZOSTAŁO", "ENEMIES LEFT", "ВРАГОВ ОСТАЛОСЬ", "ENEMIGOS RESTANTES");
        add!("support_button", "WESPRZYJ / DONACJA", "SUPPORT / DONATE", "ПОДДЕРЖКА / ПОЖЕРТВОВАНИЕ", "APOYAR / DONAR");

        I18n { lang, strings }
    }

    pub fn t(&self, key: &str) -> &str {
        self.strings
            .get(key)
            .and_then(|m| m.get(self.lang.code()))
            .copied()
            .unwrap_or(key)
    }

    pub fn set_lang(&mut self, lang: Lang) {
        self.lang = lang;
    }

    pub fn code(&self) -> &'static str {
        self.lang.code()
    }
}
