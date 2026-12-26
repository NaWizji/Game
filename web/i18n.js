const i18n = {
  en: {
    title: 'Synthwave Survival',
    start: 'Press SPACE to start',
    hud: {
      hide: 'Hide',
      mute: '🔊',
      donate: 'Donate',
      lang: 'Lang'
    },
    upgrade: {
      card1: 'Faster Fire',
      card2: 'Stronger Shots',
      card3: 'Dash Cooldown'
    }
  },
  pl: {
    title: 'Przetrwanie Synthwave',
    start: 'Naciśnij SPACJĘ, aby zacząć',
    hud: {
      hide: 'Ukryj',
      mute: '🔇',
      donate: 'Dopek',
      lang: 'Język'
    },
    upgrade: {
      card1: 'Szybszy Oгон',
      card2: 'Silniejsze Pociski',
      card3: 'Czas Dash'
    }
  },
  ru: {
    title: 'Synthwave Выживание',
    start: 'Нажмите ПРОБЕЛ, чтобы начать',
    hud: {
      hide: 'Скрыть',
      mute: '🔇',
      donate: 'Пожертвовать',
      lang: 'Язык'
    },
    upgrade: {
      card1: 'Быстрее Огонь',
      card2: 'Мощные Выстрелы',
      card3: 'Время Dash'
    }
  },
  es: {
    title: 'Synthwave Supervivencia',
    start: 'Presiona ESPACIO para comenzar',
    hud: {
      hide: 'Ocultar',
      mute: '🔇',
      donate: 'Donar',
      lang: 'Idioma'
    },
    upgrade: {
      card1: 'Fuego Más Rápido',
      card2: 'Disparos Más Potentes',
      card3: 'Enfriamiento de Dash'
    }
  }
};

let currentLang = 'en';

function setLanguage(lang) {
  currentLang = lang;
  updateHUD();
}

function getText(key) {
  return i18n[currentLang][key] || i18n.en[key];
}

function updateHUD() {
  const hud = document.getElementById('hud');
  hud.querySelector('#hudToggle').textContent = getText('hud.hide');
  hud.querySelector('#muteBtn').textContent = getText('hud.mute');
  hud.querySelector('#donateBtn').textContent = getText('hud.donate');
  const langSelect = document.getElementById('langSelect');
  langSelect.value = currentLang;
}

// Export for external use
window.i18n = { setLanguage, getText, updateHUD };
