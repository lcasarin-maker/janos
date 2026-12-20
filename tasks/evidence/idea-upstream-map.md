# Correspondencia de ideas con upstream

Registro interno de correspondencias entre fichas Janos y `storytold/craft-anything`. Anexar las nuevas tandas con la fecha de verificación, los identificadores de ficha, los enlaces públicos y su alcance. Una publicación, un claim o un merge upstream por sí solos no cierran una ficha local. El criterio y la evidencia de cierre permanecen en la ficha.

Los estados `OPEN` y `MERGED` corresponden al recurso upstream en la fecha observada. «Sin claim» indica ausencia de asignaciones y comentarios al verificar los issues. Antes de reclamar trabajo, actualizar la comprobación de duplicados y claims en upstream.

## 2026-12-20 · Nueve ideas publicadas

Consulta de lectura a GitHub a las 06:39 UTC. Los nueve issues estaban `OPEN`, con cero asignaciones y cero comentarios. No hay claim registrado para esta tanda.

| Ficha local | Issue upstream | Alcance de correspondencia |
|---|---|---|
| `JANOS-R2-4-EE0CAF585DEC` | [#3113](https://github.com/storytold/craft-anything/issues/3113) | Árbol de accesibilidad de apps nativas en Linux (AT-SPI). |
| `JANOS-R2-9-9A15734B6365` | [#3114](https://github.com/storytold/craft-anything/issues/3114) | Ajuste independiente de razonamiento extendido de Claude Code, en configuración gráfica y headless. |
| `JANOS-R2-9-EB9C904AA804` | [#3115](https://github.com/storytold/craft-anything/issues/3115) | Parcial: resumen persistente de las limitaciones del sitio reconstruido. La descarga de imágenes con confirmación de propiedad sigue fuera del issue. |
| `JANOS-R3-11-2CDC06EDD79B` | [#3116](https://github.com/storytold/craft-anything/issues/3116) | Parcial: únicamente tablas de metadatos IL2CPP 35 y 38. Godot formato 4 sigue separado. |
| `JANOS-R2-4-EB227158E5E0` | [#3117](https://github.com/storytold/craft-anything/issues/3117) | Cierre normal y acotado de la app nativa capturada en Windows. |
| `JANOS-R2-7-32D875F020D8` | [#3118](https://github.com/storytold/craft-anything/issues/3118) | Registro inicial de pruebas de un proyecto y distinción entre fallos previos y regresiones. |
| `JANOS-R3-9-956A4788D739` | [#3119](https://github.com/storytold/craft-anything/issues/3119) | Exportación de geometría estática Unreal en formato de intercambio. La ficha conserva su criterio de materiales y limitaciones declaradas. |
| `JANOS-R3-9-6E0F763B196D` | [#3120](https://github.com/storytold/craft-anything/issues/3120) | Parcial: ampliación a formatos de audio Unreal documentados, con PCM como ejemplo. Bink Audio y audio por partes no están garantizados por el cuerpo del issue. |
| `JANOS-R5-2-3C08F6D2013B` | [#3121](https://github.com/storytold/craft-anything/issues/3121) | Finalización de capturas de consola en Windows Server 2022 tras una salida normal, con limpieza acotada. |

## 2026-12-20 · Equivalencias de trabajo ya fusionado upstream

Base upstream comprobada `7a7c4017adddccf4f41d9dfefa854d81c30f9e0f`.

| Ficha local | PR upstream | Estado | Correspondencia y situación local |
|---|---|---|---|
| `JANOS-R2-8-BEAAC4D4BB74` | [#2863](https://github.com/storytold/craft-anything/pull/2863), [#2909](https://github.com/storytold/craft-anything/pull/2909) | `MERGED` | #2863 implementa el candado único durante la lectura y escritura de `craft.json` ([commit](https://github.com/storytold/craft-anything/commit/a348fd398b0cfc2a3987896ce86cfa92bff91806)). #2909 completa la protección ante un manifiesto ilegible ([commit](https://github.com/storytold/craft-anything/commit/6a6244959983b91cb35b32cb428e56b682a3ed0b)). Evitar duplicar PR upstream. Absorción y control discriminante locales pendientes de validación e integración. |

## 2026-12-20 · Cuatro ideas adicionales y un comentario

Consulta de lectura a GitHub a las 06:41 UTC. Los cuatro issues estaban `OPEN`, con cero asignaciones y cero comentarios. No hay claim registrado para esta tanda.

| Ficha local | Issue upstream | Alcance de correspondencia |
|---|---|---|
| `JANOS-R1-5-527530A7A3E8` | [#3122](https://github.com/storytold/craft-anything/issues/3122) | Parcial: paquetes Rizin para Linux y macOS condicionados a digest verificado y extracción acotada. Chromium sigue separado. |
| `JANOS-R5-7-9B5ED3063352` | [#3123](https://github.com/storytold/craft-anything/issues/3123) | Verificación del inicio rápido completo en Windows limpio. |
| `JANOS-R2-7-E6D4F967CDF7` | [#3123](https://github.com/storytold/craft-anything/issues/3123) | Parcial: sólo las filas de toolchain con proyectos reales en Windows. Las demás comprobaciones de .NET, Maven, Gradle y Unity conservan el criterio local. |
| `JANOS-R2-4-70E00E98A4AE` | [#3124](https://github.com/storytold/craft-anything/issues/3124) | Validación en escritorios macOS y Linux X11/XWayland, con limitaciones del escritorio bloqueado y aplicación lanzada por otra ventana. |
| `JANOS-R2-2-DAF3B5E29F39` | [#3125](https://github.com/storytold/craft-anything/issues/3125) | Validación de compilación y continuidad de sesión en perfil desktop de DeepSeek Harness. |

| Ficha local | Contribución upstream | Alcance de correspondencia |
|---|---|---|
| `JANOS-R5-5-BD6A87F81608` | [Comentario en #769](https://github.com/storytold/craft-anything/issues/769#issuecomment-7882039968) | Aporte al issue existente sobre revisión de traducciones del aviso de sustitución del builder. La revisión humana de los catálogos sigue pendiente. |

## 2026-12-20 · Una idea adicional y dos comentarios

Recibos verificados en esta tanda a las 06:43 UTC. El issue #3126 estaba `OPEN`, sin asignados; no hay claim registrado.

| Ficha local | Issue upstream | Alcance de correspondencia |
|---|---|---|
| `JANOS-R2-10-7FD998BD30B8` | [#3126](https://github.com/storytold/craft-anything/issues/3126) | Parcial: llevar al frente una ventana nativa de un pin ya en ejecución en Windows/Linux. Identificar y enfocar también la ventana de un proceso hijo sigue en el criterio local. |

| Ficha local | Contribución upstream | Alcance de correspondencia |
|---|---|---|
| `JANOS-R5-4-00FDDC918841` | [Comentario en #73](https://github.com/storytold/craft-anything/issues/73#issuecomment-7882049990) | Verificación residual de detección de LM Studio con puertos configurados no predeterminados. La comprobación de su configuración en los tres sistemas operativos queda pendiente. |
| `JANOS-R1-6-36300096198F` | [Comentario en #1077](https://github.com/storytold/craft-anything/issues/1077#issuecomment-7882050596) | Verificar con Unity Hub en ejecución y distinguirlo de la detección de editores existente en #1467. La acreditación local sigue pendiente. |

## 2026-12-20 · Referencias de PR abiertas

Las PR amplias #416 y #503 siguen abiertas. El mantenedor incorporó sus objetivos a R2.11 y R2.12 y solicitó desglosar el trabajo. Las referencias permiten evitar publicaciones redundantes; no constituyen claims, implementación acreditada ni cierre local.

| Ficha local | PR upstream | Alcance |
|---|---|---|
| `JANOS-R2-11-20967385E446` | [#416](https://github.com/storytold/craft-anything/pull/416) | Referencia a la propuesta de ejecución y persistencia de goals (incluye pausas, exclusión y tiempo activo). |
| `JANOS-R2-11-5083B0D0902F` | [#416](https://github.com/storytold/craft-anything/pull/416) | Referencia a la propuesta de ejecución y persistencia de goals (incluye pausas, exclusión y tiempo activo). |
| `JANOS-R2-11-8E52FAE4BAF9` | [#416](https://github.com/storytold/craft-anything/pull/416) | Referencia a la propuesta de ejecución y persistencia de goals (incluye pausas, exclusión y tiempo activo). |
| `JANOS-R2-11-C435E6171EBC` | [#416](https://github.com/storytold/craft-anything/pull/416) | Referencia a la propuesta de ejecución y persistencia de goals (incluye pausas, exclusión y tiempo activo). |
| `JANOS-R2-11-CEC472B90DEA` | [#416](https://github.com/storytold/craft-anything/pull/416) | Referencia a la propuesta de ejecución y persistencia de goals (incluye pausas, exclusión y tiempo activo). |
| `JANOS-R2-12-FEE3CD4F0E45` | [#503](https://github.com/storytold/craft-anything/pull/503) | Referencia a la propuesta de proveedores de activos, selección/modelos, límites, contabilidad, pruebas live y compatibilidad. |
| `JANOS-R2-12-101654D256BA` | [#503](https://github.com/storytold/craft-anything/pull/503) | Referencia a la propuesta de proveedores de activos, selección/modelos, límites, contabilidad, pruebas live y compatibilidad. |
| `JANOS-R2-12-6AEE04CDB3A0` | [#503](https://github.com/storytold/craft-anything/pull/503) | Referencia a la propuesta de proveedores de activos, selección/modelos, límites, contabilidad, pruebas live y compatibilidad. |
| `JANOS-R2-12-8BF08B294B7A` | [#503](https://github.com/storytold/craft-anything/pull/503) | Referencia a la propuesta de proveedores de activos, selección/modelos, límites, contabilidad, pruebas live y compatibilidad. |
| `JANOS-R2-12-322282D4D1CE` | [#503](https://github.com/storytold/craft-anything/pull/503) | Referencia a la propuesta de proveedores de activos, selección/modelos, límites, contabilidad, pruebas live y compatibilidad. |
| `JANOS-R2-12-E311070C8180` | [#503](https://github.com/storytold/craft-anything/pull/503) | Referencia a la propuesta de proveedores de activos, selección/modelos, límites, contabilidad, pruebas live y compatibilidad. |
| `JANOS-R2-4-1564B5910F3E` | [#2750](https://github.com/storytold/craft-anything/pull/2750) | PR abierta de alcance exacto: captura de la ventana de una aplicación Wayland mediante el portal de capturas. Referencia sin claim ni cierre local. |

## 2026-12-20 · Quinta tanda

Recibos verificados a las 06:51 UTC. El issue #3127 estaba `OPEN`, sin asignados y sin claim registrado.

| Ficha local | Issue upstream | Alcance de correspondencia |
|---|---|---|
| `JANOS-R5-7-204385D8C691` | [#3127](https://github.com/storytold/craft-anything/issues/3127) | Propuesta de una prueba de rebuild en Windows con un pin Frozen todavía en ejecución. Su acreditación local queda pendiente. |

| Ficha local | Contribución upstream | Alcance de correspondencia |
|---|---|---|
| `JANOS-R2-9-8CB3CB6B875C` | [Comentario en #847](https://github.com/storytold/craft-anything/issues/847#issuecomment-7882167376) | Paridad en macOS entre el menú Edit → Paste y el atajo de teclado cuando el portapapeles contiene sólo una imagen. Pendiente de comprobar en producto. |
| `JANOS-R2-9-2CF34A199314` | [Comentario en #50](https://github.com/storytold/craft-anything/issues/50#issuecomment-7882167982) | Verificación residual de texto vietnamita con la fuente predeterminada y sin instalar un paquete adicional, dentro de R2.9. Pendiente de comprobación local. |

## 2026-12-20 · Sexta a octava tandas

Los cinco issues nuevos estaban `OPEN` y sin asignados al verificar sus recibos. No se reclamó trabajo. El acumulado del registro es de veinte issues publicados y ocho comentarios aportantes.

| Ficha local | Issue upstream | Alcance de correspondencia |
|---|---|---|
| `JANOS-R2-2-EADADB0A10FE` | [#3128](https://github.com/storytold/craft-anything/issues/3128) | Comprobar en OpenCode 2.x real si persiste el aviso de token desconocido tras el filtro. |
| `JANOS-R2-9-2BB0854B72F7` | [#3129](https://github.com/storytold/craft-anything/issues/3129) | Parcial: contraste de controles del sistema de diseño. Otras decisiones visuales conservan su criterio local. |
| `JANOS-R5-2-DDE2A4CA4A87` | [#3130](https://github.com/storytold/craft-anything/issues/3130) | Reproducir intermitencia de captura de consola en Windows con la suite completa de Platform. |
| `JANOS-R3-11-D66BB0B5D091` | [#3132](https://github.com/storytold/craft-anything/issues/3132) | Benchmark con fixture sintético, para medir tiempo y memoria de la enumeración al límite. |
| `JANOS-R2-2-E54C4D4DABFF` | [#3133](https://github.com/storytold/craft-anything/issues/3133) | Verificación mínima con Kimi Code CLI de herramientas, cambios y continuidad de sesión. |

| Ficha local | Contribución upstream | Alcance de correspondencia |
|---|---|---|
| `JANOS-R5-1-53073EE487A8` | [Comentario en #799](https://github.com/storytold/craft-anything/issues/799#issuecomment-7882222296) | Verificación residual de arranque y renderer en Windows frente a un fallo de adaptador. |
| `JANOS-R2-2-C33A515B66C2` | [Comentario en #1111](https://github.com/storytold/craft-anything/issues/1111#issuecomment-7882244016) | Verificación de OpenCode remoto desde un host de pruebas controlado, selección de modelo y razonamiento. |
| `JANOS-R5-3-D43FDCE27091` | [Comentario en #1478](https://github.com/storytold/craft-anything/issues/1478#issuecomment-7882244631) | Verificación con backend local que distinga un build completado de otro sin avance. |

### Referencias para evitar duplicados

Se registran correspondencias comprobadas con el alcance de las fichas, sin claim, nueva publicación ni acreditación de cierre. La validación de producto pendiente sigue en cada ficha.

| Ficha local | Referencia upstream | Alcance |
|---|---|---|
| `JANOS-R2-2-346A8ED56D80` | [#1450](https://github.com/storytold/craft-anything/issues/1450), [#1117](https://github.com/storytold/craft-anything/issues/1117), [#1927](https://github.com/storytold/craft-anything/issues/1927) | Referencias abiertas sobre CI y verificación Windows. |
| `JANOS-R2-2-3FAA0A76CD12` | [#2708](https://github.com/storytold/craft-anything/issues/2708) | Abierto: comprobación del layout real del bundle ZCode en macOS. |
| `JANOS-R2-4-2C80ABAB8705` | [#2748](https://github.com/storytold/craft-anything/issues/2748), [#1113](https://github.com/storytold/craft-anything/pull/1113) | #2748 abierta, #1113 cerrada sin fusionar. Sesiones de entrada reproducibles con capturas. |
| `JANOS-R2-5-116419537DD6` | [#1441](https://github.com/storytold/craft-anything/issues/1441), [#2748](https://github.com/storytold/craft-anything/issues/2748) | Abiertas: comprobación de respuesta visual del self-test tras entrada guionizada. |
| `JANOS-R2-5-811D8E3FDDC1` | [#2748](https://github.com/storytold/craft-anything/issues/2748), [#1590](https://github.com/storytold/craft-anything/issues/1590) | Comprobaciones de comportamiento a partir del guion; #1590 ya comentada. |
| `JANOS-R2-7-1347C69D0430` | [#2175](https://github.com/storytold/craft-anything/issues/2175) | Referencia parcial sobre tecnología solicitada y selección del motor de Make. |
| `JANOS-R3-11-947987AEC8AC` | [#2160](https://github.com/storytold/craft-anything/issues/2160) | Abierta: arranque automático del backend sustituto basado en grabación. |
| `JANOS-R3-9-08890CE33CF9` | [#2751](https://github.com/storytold/craft-anything/issues/2751) | Abierta: residual de diseño de Unreal 5/IoStore y formatos de contenedor. |
| `JANOS-R3-9-FA0F9AE8DA00` | [#2751](https://github.com/storytold/craft-anything/issues/2751) | Abierta: residual de diseño de extracción de imágenes IoStore, dependiente del soporte Unreal 5. |
| `JANOS-R5-3-ECB41E094C98` | [#2774](https://github.com/storytold/craft-anything/pull/2774), [#2875](https://github.com/storytold/craft-anything/pull/2875), [#2879](https://github.com/storytold/craft-anything/pull/2879), [#2883](https://github.com/storytold/craft-anything/pull/2883) | Fusionadas: posible absorción de la elección y aplicación de límites. Conciliación local pendiente. |
| `JANOS-R5-7-B3625C6ADBAC` | [#2890](https://github.com/storytold/craft-anything/issues/2890) | Abierta con asignación del mantenedor: instalación de Ghidra en macOS. |
| `JANOS-R5-2-F96F8C800FE8` | — | Mantenimiento de runtimes de acciones CI diferido. |
| `JANOS-R3-3-5CC0421D43C9` | ROADMAP upstream, filas verificadas 3100–3107 | Marcadas como completadas upstream: posible absorción de attach, resume y detach; pendiente de comprobar en la base local. |
| `JANOS-R2-2-066FA445CC2C` | [#206](https://github.com/storytold/craft-anything/issues/206), [#636](https://github.com/storytold/craft-anything/issues/636), [#2110](https://github.com/storytold/craft-anything/issues/2110) | Abiertas: verificación de adaptadores de agentes; queda por acreditar activación y conducta live. |
| `JANOS-R5-4-C2819768FD12` | [#3047](https://github.com/storytold/craft-anything/issues/3047) | Referencia activa de alcance exacto: build live con una lista reducida de herramientas y modelo local pequeño. |
| `JANOS-R5-5-DF1BF5C0BC08` | [#2110](https://github.com/storytold/craft-anything/issues/2110) | Verificación live diferida. |
| `JANOS-R5-5-E62EF660EDED` | [#991](https://github.com/storytold/craft-anything/pull/991) | Fusionada; queda verificación live del build Gemini y llamadas a herramientas. |
| `JANOS-R2-9-DD4146E5475A` | [#664](https://github.com/storytold/craft-anything/pull/664) | Fusionada; validación real multicuenta/remota pendiente en ámbito privado. |
| `JANOS-R2-9-6438DFD4EF0E` | [#1054](https://github.com/storytold/craft-anything/issues/1054), [#1055](https://github.com/storytold/craft-anything/issues/1055), [#1459](https://github.com/storytold/craft-anything/issues/1459), [#1178](https://github.com/storytold/craft-anything/issues/1178) | Cobertura parcial de inicio de sesión y lanzamiento de navegador; no se identificó propuesta adicional acreditada. |

## 2026-12-20 · Nuevos recibos y referencias

Se añaden seis issues y dos comentarios cuyos recibos fueron verificados. El acumulado del registro es de veintiséis issues publicados y diez comentarios aportantes. Se conserva el estado de cada ficha; la aportación pública no acredita todavía la validación local. No se reclamó trabajo. La referencia a #3133 corresponde a una publicación ya registrada en la tanda anterior.

| Ficha local | Issue upstream | Alcance de correspondencia |
|---|---|---|
| `JANOS-R2-9-A50F23EE8702` | [#3135](https://github.com/storytold/craft-anything/issues/3135) | Investigar pérdida intermitente de conexión del navegador en capturas consecutivas; falta una reproducción determinista. |
| `JANOS-R5-7-930505896868` | [#3136](https://github.com/storytold/craft-anything/issues/3136) | Verificar el quick start de reconstrucción en Linux limpio, con pantalla real y sesión Wayland. |
| `JANOS-R5-7-54DAD5E1F1EE` | [#3137](https://github.com/storytold/craft-anything/issues/3137) | Medir discrepancias visuales en un clon fluido para valorar los umbrales de 4/2/8 px. |
| `JANOS-R5-7-4116FA27834D` | [#3138](https://github.com/storytold/craft-anything/issues/3138) | Reproducir y comprobar la captura final de una aplicación Electron cuya ventana queda detrás de otras. |
| `JANOS-R5-7-2526B5A038AB` | [#3139](https://github.com/storytold/craft-anything/issues/3139), [#3133](https://github.com/storytold/craft-anything/issues/3133) | #3139 corresponde a Factory Droid y WorkBuddy. #3133 aporta una referencia parcial de Kimi Code; falta acreditar los registros MCP de las tres aplicaciones reales. |
| `JANOS-R5-4-5E9191379323` | [#3140](https://github.com/storytold/craft-anything/issues/3140) | QA de imágenes decodificables PNG, JPEG, WebP y GIF, orden de imágenes intercaladas con texto y placeholder al reanudar. Al verificar el recibo estaba en `Backlog` y sin asignado. El ensayo con proveedor vivo depende de disponibilidad. |

| Ficha local | Contribución upstream | Alcance de correspondencia |
|---|---|---|
| `JANOS-R5-2-002C7780A40C` | [Comentario en #579](https://github.com/storytold/craft-anything/issues/579#issuecomment-7883072793) | Medir CPU en Windows 11 durante inactividad, build y captura web, e investigar la demora de captura. |
| `JANOS-R2-9-205DB6D49592` | [Comentario en #2043](https://github.com/storytold/craft-anything/pull/2043#issuecomment-7883101575) | Obtener un evento real anonimizado de Claude Code al exceder el contexto e identificar si contiene un campo tipado. |

### Referencias para evitar duplicados

Correspondencias con trabajo upstream existente. Las comprobaciones de producto pendientes conservan el criterio de cada ficha.

| Ficha local | Referencia upstream | Alcance |
|---|---|---|
| `JANOS-R2-9-02B8DF59052E` | [#20](https://github.com/storytold/craft-anything/issues/20) | Tamaño del icono instalado comparado con los iconos del sistema macOS. |
| `JANOS-R2-2-EA1995B77BF6` | [#116](https://github.com/storytold/craft-anything/issues/116), [#585](https://github.com/storytold/craft-anything/issues/585) | Detectar Hermes nativo al iniciar la aplicación desde un launcher de Windows y recuperar el texto del error reportado. |
| `JANOS-R2-9-A05A8D9EEF16` | [#1639](https://github.com/storytold/craft-anything/issues/1639), [#1641](https://github.com/storytold/craft-anything/issues/1641) | Pendiente la comprobación en un Mac con pantalla de más de 8192 px. |
| `JANOS-R5-2-9A68C019F9D2` | [#1584](https://github.com/storytold/craft-anything/issues/1584), [#1622](https://github.com/storytold/craft-anything/issues/1622) | Medición comparable del perfil de desarrollo en Linux, macOS y Windows GNU. |
| `JANOS-R5-7-62C55695CF24` | [#2272](https://github.com/storytold/craft-anything/pull/2272) | PR abierta con claim; prueba de selección por idioma de un APK real autorizado. |
| `JANOS-R5-7-E472949702F4` | [#2272](https://github.com/storytold/craft-anything/pull/2272) | PR abierta con claim; comprobar las herramientas adb pendientes y conciliar `docs/tool-status.md`. |
| `JANOS-R5-7-38F38A75BCE2` | [#1048](https://github.com/storytold/craft-anything/pull/1048) | PR abierta de alcance parcial sobre reconstrucción web. Falta acreditar los builds Clean room de web y aplicación de extremo a extremo. |
| `JANOS-R5-7-3B7284F8D3F4` | [#2913](https://github.com/storytold/craft-anything/issues/2913) | Trabajo de CI de macOS separado; sigue pendiente la revisión visual del DMG real. |
| `JANOS-R5-7-10D88722212D` | [#1754](https://github.com/storytold/craft-anything/pull/1754), [#1155](https://github.com/storytold/craft-anything/pull/1155) | PR cerradas; faltan las comprobaciones locales de ventana de contexto con LM Studio y llama.cpp reales. |
| `JANOS-R5-7-5DC3298BAB6C` | [#2890](https://github.com/storytold/craft-anything/issues/2890) | Referencia activa para instalación y uso de Ghidra en macOS. |
| `JANOS-R2-9-9836A9993789` | [#1788](https://github.com/storytold/craft-anything/issues/1788), [#2534](https://github.com/storytold/craft-anything/issues/2534) | Ya contemplan la propuesta de utilizar fotogramas de vídeo; queda el criterio de compatibilidad de códecs y licencias del decodificador. |
| `JANOS-R2-9-2CF1FE94367C` | [#571](https://github.com/storytold/craft-anything/issues/571) | La comprobación con escritorio de dos GPU y portátil Intel/NVIDIA ya fue solicitada. |
| `JANOS-R5-1-0C19B3190A2E` | [#1929](https://github.com/storytold/craft-anything/issues/1929) | Existen diagnóstico y workaround; falta acreditar que GNOME retira la indicación de arranque al lanzar la aplicación. |

## 2026-12-20 · Referencias adicionales verificadas

Correspondencias de ideas con issues y PR preexistentes. Se conserva el estado local de cada ficha y el acumulado de publicaciones.

| Ficha local | Referencia upstream | Estado verificado y alcance |
|---|---|---|
| `JANOS-R2-2-4070ADFDB818` | [#259](https://github.com/storytold/craft-anything/issues/259) | `OPEN`, reporte de Windows. Falta comprobar la ruta de Claude.app en macOS. |
| `JANOS-R2-9-CBA5A6CDA4FB` | [#810](https://github.com/storytold/craft-anything/issues/810) | `OPEN`. Falta reproducir el fallo de inicio de Brave Helper en macOS y comprobar el arranque. |
| `JANOS-R5-3-CEE6E205F3A8` | [#736](https://github.com/storytold/craft-anything/issues/736) | `OPEN`. Pendiente acreditar la parada de Gemini CLI en Windows ante una construcción vacía y el efecto de Try again. |
| `JANOS-R5-4-D76624328B7C` | [#140](https://github.com/storytold/craft-anything/issues/140) | `CLOSED`. Falta probar el selector de Bionic y LM Studio en producto actual e identificar cualquier condición residual. |
| `JANOS-R5-3-E552CA172AA0` | [#2431](https://github.com/storytold/craft-anything/issues/2431) | `OPEN`. Faltan el log del turno vacío al reanudar Claude Code en Windows, la causa del uso cero y la prueba correctiva. |
| `JANOS-R5-5-35BCAB9D7999` | [#2504](https://github.com/storytold/craft-anything/issues/2504) | `OPEN`. Pendiente verificar en OpenRouter real el marcado de modelos gratuitos y la ejecución o aviso al alcanzar el límite diario. |
| `JANOS-R5-5-118149308AE7` | [#1585](https://github.com/storytold/craft-anything/issues/1585) | `CLOSED`. Falta comprobar continuidad en un build real de Claude tras compactación y reanudación. |
| `JANOS-R5-7-F605AA273F36` | [#686](https://github.com/storytold/craft-anything/pull/686), [#969](https://github.com/storytold/craft-anything/pull/969), [#174](https://github.com/storytold/craft-anything/issues/174) | PR #686 y #969 cerradas, issue #174 `CLOSED`. Referencias a edición in situ, adjuntar carpeta y diagnóstico. Aún faltan builds de extremo a extremo por ambas vías. |
| `JANOS-R2-2-EF32AE320B55` | [#2708](https://github.com/storytold/craft-anything/issues/2708) | `OPEN`. Referencia a ZCode headless en Windows; se mantienen las pruebas de integración real y detección en las otras plataformas del criterio local. |
| `JANOS-R5-4-18AEB51785B7` | [#3047](https://github.com/storytold/craft-anything/pull/3047), [#751](https://github.com/storytold/craft-anything/pull/751) | PR #3047 `OPEN` y #751 cerrada. Referencias sobre modelos pequeños y diagnóstico de proyecto anidado; falta comparar rondas y plantilla en un build real. |
| `JANOS-R5-4-313452723626` | [#751](https://github.com/storytold/craft-anything/pull/751) | PR cerrada. Referencia al diagnóstico de proyecto anidado; falta demostrar que el agente corrige el resultado sin perder archivos. |
| `JANOS-R2-9-286E263F6BF7` | [#1438](https://github.com/storytold/craft-anything/issues/1438), [#981](https://github.com/storytold/craft-anything/issues/981) | Ambos `OPEN`. Referencias al check congelado; falta corroborar la finalización o recuperación del self-test de Windows con una reproducción real. |
| `JANOS-R5-7-21F2AFFBF6BE` | [#1438](https://github.com/storytold/craft-anything/issues/1438), [#981](https://github.com/storytold/craft-anything/issues/981) | Ambos `OPEN`. Falta acreditar feed, timeout, pausa y estado Needs you durante un build real de Windows con Codex y Godot. |
| `JANOS-R2-9-BD85E1C9627F` | [#1639](https://github.com/storytold/craft-anything/issues/1639), [#1641](https://github.com/storytold/craft-anything/pull/1641) | Issue `CLOSED`, PR `MERGED`; eleva el límite solicitado al adaptador. Falta limitar dimensiones restauradas/redimensionadas superiores a la capacidad de la GPU y verificar una pantalla real. |
| `JANOS-R2-11-782D21DF0A43` | [#416](https://github.com/storytold/craft-anything/pull/416) | PR `OPEN`; propuesta de goal durable con milestones y herramientas. Falta acreditar el esquema, los controles de aceptación y las herramientas Engine del criterio local. |
| `JANOS-R2-12-B573E423BAB5` | [#503](https://github.com/storytold/craft-anything/pull/503) | PR `OPEN`; propuesta de speech, efectos y música por proveedor/modelo. Sigue pendiente el criterio de persistencia del receipt antes de publicar y preservación del destino existente. |
| `JANOS-R5-5-48B4446995DE` | [#3042](https://github.com/storytold/craft-anything/pull/3042) | PR `OPEN` en la consulta del 20/12/2026; cubre el catálogo de modelos en headless. Quedan requisitos locales pendientes. Sin propuesta duplicada ni claim. |
| `JANOS-R2-2-2728CC2D93B4` | [ROADMAP upstream, filas 1793–1794](https://github.com/storytold/craft-anything/blob/7a7c4017adddccf4f41d9dfefa854d81c30f9e0f/docs/ROADMAP.md#L1793-L1794), [#2162](https://github.com/storytold/craft-anything/pull/2162), [#1798](https://github.com/storytold/craft-anything/issues/1798), [#1794](https://github.com/storytold/craft-anything/issues/1794) | Ya previsto en el ROADMAP. #2162 cubre la API y las otras referencias abordan problemas relacionados; queda por verificar las capacidades concretas de los demás proveedores reales. Sin propuesta duplicada ni claim. |
