# Fuentes y metodología

Consulta del 10 de diciembre de 2026. Los datos corresponden a **ROB RUN de Kefir**, en Steam. La compilación del juego citada por RobRun City para las fichas con dispersión y retroceso es la del 1 de diciembre de 2026.

## Ampliación a 46 variantes

El archivo `profiles.json` aportado en `ROB_RUN_Codex.zip` amplió el inventario a 17 armas. Los IDs del ZIP se enlazaron por familia y MK con los IDs existentes de SixNine. Se conservaron las referencias de patrón y los ajustes de entrada ya registrados. Las 19 variantes incorporadas tienen patrón, dispersión y ajuste inicial pendientes. Las tres PDW90 y la LM 249 MK2 figuran con disponibilidad sin confirmar. [Catálogo de RobRun City](https://robrun.city/weapons) · [Contenido extraído](https://robrun.city/datamining)

| Kit | Arma principal | Arma secundaria |
| --- | --- | --- |
| Patrulla, etapa 2 | UMP (CB45) MK1 | DP-9 MK1 |
| Patrulla, etapa 3 | UMP (CB45) MK2 | DP-9 MK1 |
| Sargento I | Harris 500 MK2 | DP-9 MK2 |
| Sargento II | UMP (CB45) MK3 | DP-9 MK2 |
| Teniente I | M4 (RC 5.56) MK2 | LBR-44 MK1 |
| Capitán | AP Scalar MK2 | Vulture 50 MK1 |

Cada kit referencia el mismo registro que usa el catálogo para esa arma y versión. [Guía de kits de policía](https://robrunmap.wiki/systems/police-and-arrests/#cop-loadouts)

## Datos de retroceso de la selección inicial

| Nombre en la app | Nombre en las fichas | RPM | Cargador MK1 / MK2 / MK3 | Patrón y dispersión |
| --- | --- | ---: | --- | --- |
| AK | KL-545 | 600 | 30 / 30 / 45 | Publicados por RobRun City |
| M4 | RC 5.56 | 667 | 30 / 30 / 50 | Publicados por RobRun City |
| STAR-H | STAR-H | 500 | 20 / 20 / 40 | Publicados por RobRun City |
| SR Reaper | SR Reaper | 750 | 20 / 20 / 40 | Publicados por RobRun City |
| AP Scalar | AP Scalar | 1.000 | 25 / 25 / 45 | Publicados por RobRun City |
| PDW90 | PDW90 | 857 | 50 / 50 / 50 | Pendientes en las fichas consultadas |
| UMP | CB45 | 545 | 25 / 25 / 40 | Publicados por RobRun City |
| JP-7 | JP-7 | 750 | 25 / 25 / 40 | Publicados por RobRun City |
| MC-10 | MC-10 | 667 | 20 / 20 / 40 | Publicados por RobRun City |

## Ajuste vertical inicial

El punto de partida del **AK** se mantiene en 2 cuentas cada 10 ms, la cadencia aportada por el usuario. Para estimar la fuerza de las armas con patrón publicado se sumó el desplazamiento vertical ascendente de los primeros tres intervalos entre disparos y se dividió por su duración total. Se comparó esa velocidad con la velocidad ascendente media del patrón completo del AK MK2, se multiplicó la razón por 2 y se redondeó a cuentas enteras. Se usa el inicio del patrón para dar prioridad al retroceso de una ráfaga corta. La estimación de entrada supone que las unidades del gráfico son comparables entre las fichas. La conversión a movimiento de la mira dentro del juego sigue pendiente de medir con el mouse y la sensibilidad del usuario. [Patrón del AK](https://robrun.city/weapons/kl-545) · [Patrón de la UMP](https://robrun.city/weapons/cb45) · [Patrón de la AP Scalar](https://robrun.city/weapons/ap-scalar) · [JP-7](https://robrun.city/weapons/jp-7) · [MC-10](https://robrun.city/weapons/mc-10)

| Arma | MK1 | MK2 | MK3 | Procedencia |
| --- | ---: | ---: | ---: | --- |
| AK | 2 | 2 | 2 | Referencia del usuario |
| M4 | 3 | 3 | 3 | Estimación por patrón |
| STAR-H | 4 | 3 | 3 | Estimación por patrón |
| SR Reaper | 4 | 3 | 3 | Estimación por patrón |
| AP Scalar | 5 | 4 | 4 | Estimación por patrón |
| UMP (CB45) | 3 | 3 | 3 | Estimación por patrón |
| JP-7 | 3 | 3 | 3 | Estimación por patrón |
| MC-10 | 3 | 3 | 3 | Estimación por patrón |
| PDW90 | 3 | 3 | 3 | Ajuste de prueba editable. Patrón pendiente |

Valores en cuentas de mouse por intervalo de 10 ms, al 100 %. RobRun City lista la PDW90 como contenido de los archivos del juego y las otras fichas consultadas discrepan sobre su disponibilidad. El ajuste de prueba de la PDW90 adopta el valor de entrada de las otras SMG con recomendaciones de 3 cuentas. Su cargador y cadencia se muestran de forma independiente de su patrón pendiente. [PDW90 en RobRun City](https://robrun.city/datamining) · [Ficha PDW90 en Wikily](https://wikily.gg/rob-run/weapons/pdw90-mk1)

## Procedencia de los campos

- **Verificado en fuentes**. RPM y cargadores coinciden entre las fichas modernas consultadas. La dispersión de seis familias se reproduce a partir del campo publicado para ADS a 10 m, primer disparo y dispersión máxima. La corroboración es documental. [Catálogo de RobRun City](https://robrun.city/weapons) · [Wikily](https://wikily.gg/rob-run/weapons/) · [RobRunWiki.run](https://robrunwiki.run/weapons)
- **Equipo policial**. Las fichas de kits describen el CB45 MK1 y MK2 de patrulla, el CB45 MK3 de Sargento II, el RC 5.56 MK2 de Teniente I y el AP Scalar MK2 de Capitán. UMP es la etiqueta solicitada para el CB45 en la app. [Kits policiales de RobRun City](https://robrun.city/police) · [Kits de RobRunMap](https://robrunmap.wiki/systems/police-and-arrests/) · [Ficha del CB45](https://robrun.city/weapons/cb45)
- **Referencia publicada**. Las fichas de RobRun City incluyen los desplazamientos X/Y de la animación de retroceso por versión. Se cambió la escala de presentación multiplicando los desplazamientos de origen por 1.000. Se acumulan desde el primer disparo (0,0) y se muestran los primeros puntos correspondientes al cargador publicado. En los casos en que la animación de origen cubre más disparos, se recorta a esa capacidad. El módulo de calibración permite medir la conversión a cuentas del mouse por eje. [KL-545](https://robrun.city/weapons/kl-545) · [RC 5.56](https://robrun.city/weapons/rc-5-56) · [STAR-H](https://robrun.city/weapons/star-h) · [SR Reaper](https://robrun.city/weapons/sr-reaper) · [AP Scalar](https://robrun.city/weapons/ap-scalar)
- **Estimado en el simulador**. El resultado con compensación es una proyección lineal de la intensidad sobre el patrón de referencia o la muestra local. Las RPM enteras de las fichas se traducen al intervalo de disparo más próximo en milisegundos. Para el PDW90 coincide con el intervalo de 0,07 s publicado. [PDW90 MK1 en ROB RUN Pro](https://robrun.pro/pl/items/pdw90_m1)
- **Pendiente de calibración**. El PDW90 mantiene vacíos de origen en patrón, X/Y y dispersión. Todas las variantes requieren ingresar medidas o factores locales antes de exportar Lua. El 100 % representa intensidad nominal en el control y los 10 ms son la preferencia inicial facilitada por el usuario.
- **Discrepancias**. Algunas guías del build 0.7.0.4005 daban valores menores para AP Scalar, STAR-H o PDW90, entre otras armas. El catálogo adopta los RPM corroborados por las fichas posteriores. [Guía del build 0.7.0.4005](https://robrungg.wiki/database/weapons/) · [Recopilación de diciembre](https://robrunplay.com/weapons)
- **Nombres comunes**. AK es el alias de KL-545. Las guías describen el RC 5.56 como el rifle de estilo M4. Los nombres de catálogo se muestran junto a los alias. [KL-545](https://timesaver.gg/blog/rob-run-gold-ak) · [RC 5.56](https://robrun-wiki.com/en/wiki/weapons/rc-556/)
- **GitHub, Reddit y foros**. El repositorio público consultado cubre servidores y datos generales. Los hilos describen experiencias y mejoras de armas sin mediciones reproducibles de X/Y. Se usaron para contexto y búsqueda. [GitHub](https://github.com/AimeeZhang/robrunwiki-data) · [Discusión de retroceso en Reddit](https://www.reddit.com/r/robrun/comments/1ygj4a2/does_upgrading_weapon_reduces_recoil/) · [Foro de Steam](https://steamcommunity.com/app/4262460/discussions/0/564800414277636774/)
- **Imágenes**. Íconos de inventario de ROB RUN, © Kefir, vía RobRun City. El PDW90 usa el ícono de referencia de ROB RUN Pro. Las imágenes se distribuyen como referencia visual del catálogo. [RobRun City](https://robrun.city/weapons) · [PDW90 en ROB RUN Pro](https://robrun.pro/icons/pdw90_m1.webp)
- **Lua**. Se revisó la referencia V2023.5 incluida en la instalación local de Logitech G HUB. OnEvent, EnablePrimaryMouseButtonEvents, IsMouseButtonPressed, IsKeyLockOn, GetRunningTime, Sleep y MoveMouseRelative se usan para el script. La ayuda del editor de G HUB ofrece la referencia de la instalación. [Referencia pública de la API](https://studylib.net/doc/26340262/g-series-lua-api) · [Soporte de Logitech](https://support.logi.com/hc/en-us/articles/360053585533-Logitech-G-HUB)
