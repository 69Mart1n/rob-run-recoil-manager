# SixNine NoReoil

Aplicación de escritorio en español para Windows 10 y 11 (x64), con tema oscuro neutro. Guarda perfiles de retroceso localmente, muestra patrones por versión y permite activar el perfil desde la propia aplicación. También ofrece exportación Lua 5.4 para Logitech G HUB.

## Instalación

1. Cerrá la app si está abierta. Descargá y ejecutá el instalador para Windows x64. [Descargar última versión (.exe)](https://github.com/69Mart1n/rob-run-recoil-manager/releases/latest/download/SixNine-NoReoil-setup.exe)
2. Abrí **SixNine NoReoil** desde el menú Inicio. El número de versión aparece abajo a la izquierda.
3. Seleccioná un arma en la barra lateral y una de las variantes que aparezcan en la parte superior. Para el AK, el nombre del catálogo del juego es **KL-545**. Para el M4, es **RC 5.56**.
4. Buscá **policía** en el catálogo para ver las familias incluidas en los kits. La ficha de cada variante muestra el rango de policía correspondiente.

El catálogo reúne **46 variantes de 17 armas**. Las variantes de **PDW90** y **LM 249** tienen disponibilidad sin confirmar. Los perfiles nuevos vienen con la compensación pendiente. Las semiautomáticas admiten registro de muestras y simulación.

El instalador NSIS es por usuario y está sin firma digital. Incluye el instalador de WebView2 para equipos que todavía necesiten el runtime. La aplicación usa recursos locales y funciona sin conexión. El juego y G HUB son independientes de la instalación de esta app.

## Activación desde la aplicación

1. Elegí un arma y una variante, por ejemplo **AK → MK1**.
2. Pulsá **Activar AK MK1**. El **Perfil base** arranca con un ajuste inicial de prueba y queda activo en el acto. Si guardaste una calibración para tus ajustes actuales, la app aplica esa calibración. La barra de estado indica el arma, la variante y el perfil activos.
3. Con ROB RUN en primer plano, mantené **clic derecho para apuntar** y, sin soltarlo, presioná **clic izquierdo**. El ajuste inicial continuo mueve la mira hacia abajo mientras mantenés ambos clics. Con una calibración guardada, el movimiento también termina al completar su patrón.
4. Pulsá **Bloq Mayús** en la app o en ROB RUN para pausar o reanudar. También podés usar **Pausar** y **Reanudar** en la barra de estado. El estado de la app es independiente de la luz del teclado. **Desactivar** detiene el control. Podés activar otro perfil para sustituir el anterior.

Para verificar la combinación desde Windows, elegí **Probar clics** y mantené ambos botones dentro del recuadro. La mira de prueba reproduce el plan vertical del perfil seleccionado y muestra el desplazamiento en cuentas. Se detiene al soltar un botón o salir del recuadro. La prueba mueve únicamente la mira del recuadro.

El ajuste inicial continuo depende del arma y la variante. El **AK** mantiene 2 cuentas hacia abajo cada 10 ms al 100 %. La **UMP** parte de 3 y la **AP Scalar** de 5, 4 o 4 según la variante. En **Perfil seleccionado** podés editar la intensidad, las cuentas y el intervalo. Si el perfil ya está activo, usá **Aplicar cambios**. Una medición compatible guardada tiene prioridad. La [tabla de valores y fuentes](docs/fuentes.md#ajuste-vertical-inicial) indica cuáles son estimados y cuáles son ajustes de prueba.

La actualización aplica las recomendaciones a los perfiles base sin calibración que usaban el ajuste estándar continuo de 2 cuentas cada 10 ms al 100 %. Los perfiles personalizados conservan sus valores. Si un perfil personalizado carece de calibración, podés adoptar el punto de partida de su variante con **Usar ajuste inicial**.

La ampliación a 46 variantes conserva los perfiles anteriores y añade los nuevos con campos de movimiento y calibración nulos. Para probar una automática nueva, ingresá un ajuste inicial o guardá una calibración. El exportador JSON conserva los valores nulos. El generador Lua usa el perfil seleccionado y su calibración compatible.

Este modo usa movimientos relativos de la API estándar de entrada de Windows. Se ejecuta mientras la aplicación está abierta y funciona sin G HUB ni archivos Lua. El motor consulta únicamente el nombre del ejecutable asociado a la ventana en primer plano, verifica que sea ROB RUN y suspende la secuencia al cambiar de ventana. El modo es de software y respeta las restricciones de entrada aplicadas por Windows. Si Windows rechaza un movimiento, la app muestra el bloqueo y detiene la secuencia. [API SendInput de Windows](https://learn.microsoft.com/windows/win32/api/winuser/nf-winuser-sendinput)

Los movimientos relativos pueden verse afectados por los ajustes de puntero de Windows. La prueba del movimiento en cada juego depende de cómo esa aplicación recibe la entrada. Kefir contempla sanciones por macros no autorizados. [Política de sanciones de Kefir](https://kefirgames.helpshift.com/hc/en/14-rob-run/faq/1384-rob-run-ban-policy/)

## Perfiles, simulación y Lua

- **Armas y perfiles**. Elegí una versión y editá el perfil base o creá otro. Podés duplicar, eliminar, exportar como JSON e importar. Importar agrega una copia y conserva la versión del archivo. Cada versión admite varios perfiles.
- **Simulador**. Explorá la trayectoria acumulada con una intensidad ajustable, reproducí los disparos y compará las tres versiones en una escala común. El PDW90 admite comparar muestras locales guardadas en versiones distintas.
- **Calibración**. Ingresá factores medidos en cuentas del mouse por unidad del gráfico o ingresá desplazamientos manuales. Usá una fila por intervalo entre disparos, empezando entre el primer y segundo disparo. Separá X e Y con espacio o punto y coma. Podés usar coma decimal. X positivo apunta a la derecha y Y positivo, hacia abajo. Guardar vincula la muestra al mouse, DPI, Hz y sensibilidades que figuran en Ajustes.
- **Ajustes**. Los valores iniciales son Logitech G403 HERO, 800 DPI, 1.000 Hz, sensibilidad general y ADS de 0,29, con un intervalo de movimiento de 10 ms. Los cambios quedan en el perfil local de esta app. Configurá el hardware desde G HUB.
- **Generador Lua**. Abrí la pestaña del generador para exportar el perfil seleccionado a G HUB. Si hace falta, la vista indica cómo abrir la calibración. El interruptor inicial es **Bloq Mayús**. La vista previa y la exportación pasan por el compilador de Lua 5.4 integrado.

### Exportación opcional a G HUB

1. En G HUB, abrí **Scripts** en un perfil local de software para el dispositivo.
2. Creá un script y pegá el contenido exportado. Si tu versión del editor ofrece importar Lua, podés abrir el .lua directamente.
3. Con el perfil de G HUB cargado, encendé **Bloq Mayús** para habilitar la secuencia y apagalo para deshabilitarla. Si cambiás de arma o variante en la app, cargá el Lua que corresponda. Como alternativas, Mouse 4 o 5 alterna el estado y arranca desactivado al cargar el perfil. Bloq Despl y Bloq Num usan el estado de bloqueo correspondiente.
4. Con la función activa, el clic izquierdo físico inicia una sola secuencia. Si activaste el requisito ADS, también mantené el clic derecho. Soltar cualquiera de los clics requeridos interrumpe la secuencia. En modo de tecla de bloqueo también podés apagar ese estado. Al usar un botón lateral, soltá primero el disparo para finalizar el bucle y luego alterná la activación.

El archivo se aplica donde esté activo el perfil de G HUB. G HUB ejecuta los movimientos mediante MoveMouseRelative. El código generado espera los clics y emite desplazamientos relativos. La sensibilidad sirve para identificar las condiciones de calibración.

## Datos y unidades

Los RPM y cargadores se contrastaron con fichas comunitarias. El origen de la imagen, la dispersión, la procedencia del patrón y las discrepancias se detallan en `docs/fuentes.md`, incluido en el código fuente.

El gráfico publicado usa unidades de referencia. El simulador aplica una compensación lineal a la secuencia y omite la dispersión aleatoria. La calibración manual usa cuentas del mouse. Cada movimiento de la secuencia se interpola entre dos disparos con el intervalo elegido, hasta el siguiente disparo. El generador redondea la posición acumulada y calcula las diferencias enteras. La cadencia de disparo y el intervalo de movimiento se pueden consultar por separado.

SQLite se guarda en %LOCALAPPDATA%\com.robrun.recoilmanager\perfiles.sqlite3. Para respaldar la base completa, cerrá la aplicación y copiá ese archivo. Para compartir una sola calibración, usá su exportación JSON.

## Compilación

Requisitos de desarrollo en Windows x64:

- Node.js 24 y npm.
- Rust estable con el objetivo x86_64-pc-windows-msvc.
- Visual Studio Build Tools con herramientas C++ de escritorio, Windows SDK y WebView2.

Desde la carpeta del código fuente:

~~~powershell
npm ci
npm run build
cargo test --release --locked --manifest-path src-tauri/Cargo.toml --features tauri/custom-protocol
npm run desktop -- build --ci --bundles nsis
~~~

El instalador se genera en src-tauri\target\release\bundle\nsis. Para desarrollo con recarga automática, ejecutá npm run desktop -- dev.

### Código y pruebas

- src contiene las vistas React, los tipos y el simulador. src/catalog.json es la instantánea de datos que comparten React y Rust.
- src-tauri/src/domain.rs valida perfiles, versiones y sus calibraciones.
- src-tauri/src/storage.rs inicializa SQLite y administra los perfiles y su formato de intercambio.
- src-tauri/src/movement.rs construye los desplazamientos compartidos por el modo Windows y Lua. src-tauri/src/control administra la activación, los cambios de foco y el envío de movimientos en Windows.
- src-tauri/src/lua.rs genera y compila el Lua en memoria. src-tauri/src/commands.rs conecta Tauri con SQLite y los diálogos de archivo.
- Las pruebas Rust cubren el catálogo, persistencia tras reinicio, importación aditiva, sintaxis Lua 5.4, activación y cambios de dispositivo. La prueba de eventos ejecuta el Lua con funciones simuladas de G HUB, de forma que se pueden medir los desplazamientos sin mover el puntero.

### Verificación de la versión 1.1.0

El instalador terminó con código 0 en Windows 10 x64, compilación 19045. Desde la app instalada se revisaron el tema oscuro, la activación de AK MK2, la pausa y reanudación con Bloq Mayús, el botón Pausar y la desactivación. Pasaron las trece pruebas automatizadas, con casos de cambio de ventana, liberación del clic y compatibilidad de perfiles. La recepción del movimiento dentro de ROB RUN y la instalación en Windows 11 se encuentran pendientes de prueba directa.

Requisitos técnicos de empaquetado. [Documentación de instaladores Windows de Tauri](https://v2.tauri.app/distribute/windows-installer/)
