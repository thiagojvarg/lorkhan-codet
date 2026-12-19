# Estudio del núcleo de VS Code (basado en fuentes reales)

Fuentes inspeccionadas (código/fuente oficial):
- `microsoft/vscode` wiki: `Source-Code-Organization` (arquitectura por capas, DI, organización del editor/workbench).
- Código fuente en `src/vs/editor/common/*` (modelo de texto, piece tree, opciones, servicios de lenguaje, cursor).
- Código fuente en `src/vs/base/common/*` (`event.ts`, `lifecycle.ts`).
- Código fuente en `src/vs/platform/*` (`instantiation`, `files`, `undoRedo`).
- Árbol real de `src/vs/` y `src/vs/editor/` vía API de GitHub.

## 1. Capas reales del núcleo

VS Code separa el `core` en capas (dependencias hacia abajo):

1. **`base`**: utilidades puras y building blocks de UI (eventos, disposable/lifecycle, colecciones, async, paths). Sin dependencias de editor/workbench.
2. **`platform`**: inyección de dependencias y servicios base compartidos (archivos, configuración, undo/redo, instantiation). No debe contener lógica específica del editor/workbench.
3. **`editor`**: núcleo de Monaco Editor (modelo de texto, cursor, view model, rendering, contribuciones del editor). Diseñado para ser reutilizable; en VS Code convive con el editor standalone de Monaco.
4. **`workbench`**: aplicación completa (explorer, tabs/editors, paneles, status bar, git, search) sobre el editor. Aquí viven la mayoría de contribuciones.
5. **`code` / `server`**: puntos de entrada (desktop Electron / server remoto).

Regla clave observada: `vs/editor` no debe tener dependencias `node` ni `electron-*` (separa `common`/`browser`).

## 2. Organización interna del editor (`vs/editor`)

- `common/`: núcleo independiente del entorno (modelo, cursor, diff, core ranges/positions, servicios de lenguaje).
- `browser/`: widget del editor y piezas dependientes de DOM.
- `contrib/`: contribuciones del editor (find, suggest, hover, folding, etc.). Se pueden quitar sin romper el editor base.
- `standalone/`: integración del editor standalone (Monaco).

Esto muestra un núcleo pequeño + funcionalidades como contribuciones registrables.

## 3. Texto y buffer: Piece Tree (pieza central de rendimiento)

Evidencia: `vs/editor/common/model/pieceTreeTextBuffer/pieceTreeBase.ts` y `pieceTreeTextBuffer.ts`.

- El buffer de texto usa una **piece tree** (árbol rojo-negro de "pieces") en vez de guardar un string monolítico mutable.
- Cada piece apunta a un buffer original o a un buffer de appended (append-only), con offset/longitud y metadatos de saltos de línea (`lineFeedCnt`, etc.).
- Ventajas: ediciones (insert/delete) son O(log N) y evitan copiar todo el archivo; bueno para archivos grandes y edición interactiva.
- `PieceTreeTextBuffer` mantiene estado BOM/EOL, y expone `getLineContent`, `getValueInRange`, offsets/posiciones, y búsqueda (`findMatchesLineByLine`).
- La normalización de EOL y el conteo de líneas se hacen sobre la estructura; el snapshot/lectura es por chunks.

Implicación para nuestro editor: usar un buffer eficiente (piece table/tree o rope). Para v1 UTF-8 de tamaño normal, un rope/piece table en Rust (`ropey` o implementación propia acotada) cumple la meta de respuesta <16ms con mínima complejidad.

## 4. Modelo de texto (`ITextModel` / `TextModel`)

Evidencia: `vs/editor/common/model.ts` (interfaz enorme) y `model/textModel.ts`.

- `TextModel` es la fuente de verdad del documento: contenido, versión, EOL, opciones de indentación, idioma, decoraciones, tokens de sintaxis, undo/redo integrado.
- Expone API rica: `getValue/getLineContent`, `applyEdits`, `pushEditOperations`, `pushStackElement`, posiciones/offsets, búsqueda, decoraciones, markers, listeners de cambios.
- Separación clara: **modelo** (datos) vs **vista** (render/scroll). La vista observa eventos del modelo.
- `IModelService` administra el ciclo de vida de modelos (`createModel`, `getModel`, `destroyModel`, eventos add/remove/language change).
- Los cambios se emiten como eventos (`onDidChangeContent`, etc.), lo que desacopla subsistemas.

## 5. Cursor y ediciones

Evidencia: `common/cursor/cursor.ts`, `cursorCommon.ts`, comandos.

- El cursor se maneja como un controlador con estado explícito (selecciones, composición IME, auto-cierre, columna deseada).
- Las ediciones se representan como operaciones (`IIdentifiedSingleEditOperation`) aplicadas al modelo; los comandos calculan operaciones + nuevo estado de cursor.
- Esto hace que undo/redo, multi-cursor y comportamientos de escritura sean deterministas.

## 6. Sistema de contribuciones/acciones (extensibilidad interna)

Evidencia: `browser/editorExtensions.ts`.

- El editor registra contribuciones (`EditorContribution`) con instanciación lazy/eager (`registerEditorContribution`).
- Comandos/acciones se registran con IDs, precondiciones (context keys) y keybindings.
- `contrib/*` (find, suggest, goto, etc.) se monta sobre el núcleo sin modificarlo.
- En workbench, las contribuciones se cargan por entrypoints `.contribution.ts` (carga modular).

Implicación para nosotros (sin plugins): mantener comandos/acciones como registros internos y módulos desacoplados, pero sin sistema de plugins ni DI pesado.

## 7. Inyección de dependencias (DI)

Evidencia: `platform/instantiation/common/instantiation.ts`, wiki.

- VS Code usa DI por constructor con decoradores de service id (`createDecorator`) y `InstantiationService`.
- Los servicios se registran como singletons (`registerSingleton`).
- Útil para una app enorme y testeable; pero añade ceremonia.

Decisión para nuestro proyecto (minimalista): **no** usar contenedor DI. Usar composición explícita de structs/servicios en Rust (pasar dependencias concretas). Mantener interfaces por traits solo donde aporte (p. ej. backend LSP / file watcher).

## 8. Eventos y ciclo de vida

Evidencia: `base/common/event.ts`, `base/common/lifecycle.ts`.

- `Emitter/Event` tipado para pub-sub desacoplado.
- `Disposable/DisposableStore` para liberar listeners/recursos de forma determinista.
- En Rust mapeamos esto a: canales (`crossbeam`/`std::mpsc`) para eventos, `Drop` para recursos, y ownership explícito (sin GC/leaks por listeners olvidados).

## 9. Undo/Redo

Evidencia: `platform/undoRedo/common/undoRedo.ts`, `model/editStack.ts`.

- Undo/redo es un servicio de plataforma con elementos por recurso/workspace, grupos y confirmación antes de deshacer en casos sensibles.
- El modelo mantiene edit stack; operaciones se apilan y se revierten con inversas.

Para v1: undo/redo por buffer (ilimitado) con operaciones inversas; suficiente y minimalista.

## 10. Servicios de lenguaje (LSP en la práctica)

Evidencia: `common/languages.ts`, `services/languageFeatures.ts`, contribuciones (suggest/hover/definition).

- El editor define registries de providers (completion, hover, definition, references, rename, formatting, code actions, diagnostics via markers).
- El núcleo del editor no "habla LSP" directamente; los providers se conectan (en VS Code desktop, muchas capacidades llegan por extensiones/servicios).
- La UI (hover, suggest widget, peek definition) consume esos providers.

Para nuestro mini-IDE: integrar LSP externo por lenguaje mediante un cliente LSP (JSON-RPC stdio) que alimente diagnósticos/autocompletado/hover/definición/referencias/rename/formateo/acciones.

## 11. Workbench: composición

Evidencia: wiki + `workbench/contrib/*`, `workbench/services/*`.

- Workbench = contenedor de contribuciones: editores, explorer de archivos, terminal, git, etc., registrados modularmente.
- `editorService`/`editorGroups` orquestan apertura de editores; el explorer y archivos son contribuciones.
- Separación "core mínimo" + contribuciones.

Para nosotros: app shell simple (árbol lateral + pestañas + área editor + panel terminal + status bar) con módulos internos, sin framework de contribuciones.

## 12. Decisiones derivadas para este proyecto

- **Mantener del núcleo de VS Code**: separación modelo/vista, buffer eficiente, operaciones de edición invertibles (undo), eventos, providers de lenguaje desacoplados, comandos con IDs.
- **Simplificar**: sin Electron, sin DI container, sin extensiones, sin remote/workbench completo, sin compatibilidad VS Code.
- **Rendimiento**: Rust nativo, GUI nativa, buffer rope/piece-table, render incremental, Tree-sitter para sintaxis, LSP en procesos externos async.
- **Alcance v1 definido**: Linux/Windows, no modal, tabs, árbol de archivos, abrir carpeta/archivo, buscar/reemplazar en archivo, undo/redo ilimitado, ir a línea, autoguardado, recarga por cambio externo, UTF-8, LSP externo (diagnósticos/autocompletado/definición/hover/formato/referencias/rename/code actions), Tree-sitter (Rust/JS-TS/Python/C-C++/Go), terminal integrada, git básico, quick open + command palette, TOML config, atajos fijos, sin plugins, restaurar carpeta y tabs, tema oscuro, números de línea + línea actual + match de brackets, formateo manual, sin telemetría, recuperación segura, confirmar cierre con cambios.
