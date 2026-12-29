(() => {
  const prefersReducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches;

  // 1. Sombra dinámica en la barra de navegación flotante al hacer scroll
  const header = document.querySelector('.site-header');
  const updateHeaderState = () => {
    if (!header) return;
    header.classList.toggle('is-scrolled', window.scrollY > 24);
  };
  updateHeaderState();
  window.addEventListener('scroll', updateHeaderState, { passive: true });

  // 2. Revelado suave de secciones (IntersectionObserver)
  const revealElements = document.querySelectorAll('.reveal');
  if (prefersReducedMotion || !('IntersectionObserver' in window)) {
    revealElements.forEach((el) => el.classList.add('is-visible'));
  } else {
    const observer = new IntersectionObserver(
      (entries) => {
        entries.forEach((entry) => {
          if (entry.isIntersecting) {
            entry.target.classList.add('is-visible');
            observer.unobserve(entry.target);
          }
        });
      },
      { threshold: 0.12, rootMargin: '0px 0px -32px 0px' }
    );
    revealElements.forEach((el) => observer.observe(el));
  }

  // 3. Reflejo especular Liquid Glass siguiendo el puntero en dispositivos con mouse/trackpad
  if (!prefersReducedMotion && window.matchMedia('(pointer: fine)').matches) {
    const glassCards = document.querySelectorAll('.glass-card');
    glassCards.forEach((card) => {
      let rafId = 0;
      card.addEventListener('pointermove', (event) => {
        if (rafId) return;
        rafId = requestAnimationFrame(() => {
          const rect = card.getBoundingClientRect();
          const x = ((event.clientX - rect.left) / rect.width) * 100;
          const y = ((event.clientY - rect.top) / rect.height) * 100;
          card.style.setProperty('--mx', `${x.toFixed(1)}%`);
          card.style.setProperty('--my', `${y.toFixed(1)}%`);
          rafId = 0;
        });
      });
    });
  }

  // 4. Control accesible de pausa/reproducción para la micro-animación de ondas
  const waveToggleBtn = document.getElementById('waveToggleBtn');
  const waveDemo = document.getElementById('waveDemo');
  if (waveToggleBtn && waveDemo) {
    if (prefersReducedMotion) {
      waveDemo.classList.add('is-paused');
      waveToggleBtn.textContent = 'Animar';
      waveToggleBtn.setAttribute('aria-label', 'Reproducir animación de ondas');
    }
    waveToggleBtn.addEventListener('click', () => {
      const paused = waveDemo.classList.toggle('is-paused');
      waveToggleBtn.textContent = paused ? 'Animar' : 'Pausar';
      waveToggleBtn.setAttribute(
        'aria-label',
        paused ? 'Reproducir animación de ondas' : 'Pausar animación de ondas'
      );
    });
  }

  // 5. Selector macOS / Windows en la sección de Instalación
  const tabButtons = document.querySelectorAll('[data-os-tab]');
  const panels = {
    macos: document.getElementById('panel-macos'),
    windows: document.getElementById('panel-windows'),
  };

  tabButtons.forEach((btn) => {
    btn.addEventListener('click', () => {
      const target = btn.getAttribute('data-os-tab');
      tabButtons.forEach((b) => {
        const active = b === btn;
        b.classList.toggle('is-active', active);
        b.setAttribute('aria-selected', String(active));
      });
      Object.entries(panels).forEach(([key, panel]) => {
        if (panel) panel.hidden = key !== target;
      });
    });
  });

  // 6. Lightbox nativo (<dialog closedby="any">) con fallback de light-dismiss para Safari
  const lightbox = document.getElementById('lightbox');
  const lightboxImg = document.getElementById('lightboxImage');
  const lightboxCaption = document.getElementById('lightboxCaption');

  if (lightbox && lightboxImg && lightboxCaption) {
    document.querySelectorAll('[data-lightbox-src]').forEach((trigger) => {
      trigger.addEventListener('click', () => {
        lightboxImg.src = trigger.getAttribute('data-lightbox-src') || '';
        lightboxImg.alt = trigger.getAttribute('data-lightbox-alt') || '';
        lightboxCaption.textContent = trigger.getAttribute('data-lightbox-caption') || '';
        lightbox.showModal();
      });
    });

    // Fallback para navegadores sin soporte de closedby="any" (ej. Safari)
    if (!('closedBy' in HTMLDialogElement.prototype)) {
      lightbox.addEventListener('click', (event) => {
        if (event.target !== lightbox) return;
        const rect = lightbox.getBoundingClientRect();
        const inside =
          rect.top <= event.clientY &&
          event.clientY <= rect.top + rect.height &&
          rect.left <= event.clientX &&
          event.clientX <= rect.left + rect.width;
        if (!inside) lightbox.close();
      });
    }
  }

  // 7. Botones de copiar código en bloques <pre><code>
  document.querySelectorAll('[data-copy-target]').forEach((button) => {
    button.addEventListener('click', async () => {
      const targetId = button.getAttribute('data-copy-target');
      const codeEl = targetId ? document.getElementById(targetId) : null;
      if (!codeEl) return;

      const originalText = button.textContent;
      try {
        await navigator.clipboard.writeText(codeEl.textContent || '');
        button.textContent = '¡Copiado!';
      } catch {
        button.textContent = 'Error';
      }
      setTimeout(() => {
        button.textContent = originalText;
      }, 1600);
    });
  });
})();
