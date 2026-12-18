import '../json/json_patch.dart';

/// The client's copy of one open screen: the runner's document with the user's input written
/// into its state, plus the optimistic operations of actions still waiting for a result
/// (SPEC 7.4). What a screen shows is [state]: the copy's state with every waiting
/// action's operations applied on top, so dropping an action's operations at its result
/// leaves exactly what the runner has said since.
class ScreenModel {
  ScreenModel(this.screen);

  final String screen;
  Map<String, dynamic>? _document;
  final _waiting = <String, List<Object?>>{};
  Object? _shownState;

  /// Set once the Screen element's `open` event has fired for this opening.
  bool hasSentOpen = false;

  Map<String, dynamic>? get document => _document;

  int? get version => _document?['version'] as int?;

  Map<String, dynamic> get elements => (_document?['elements'] as Map<String, dynamic>?) ?? const {};

  String? get root => _document?['root'] as String?;

  Object? get state => _shownState;

  void replaceDocument(Map<String, dynamic> document) {
    _document = document;
    _reshow();
  }

  /// Applies a runner `patch`; throws [JsonPatchFailed] and keeps the copy if it does not apply.
  void applyPatch(List<Object?> operations, {required int to}) {
    final patched = applyJsonPatch(_document, operations);
    if (patched is! Map<String, dynamic>) throw const JsonPatchFailed('the patch left no document');
    patched['version'] = to;
    _document = patched;
    _reshow();
  }

  /// Writes what the user entered into the copy's state at [pointer] (`$bindState`).
  void writeState(String pointer, Object? value) {
    final document = _document;
    if (document == null) return;
    final patched = applyJsonPatch(document['state'], [
      {'op': 'add', 'path': pointer, 'value': value},
    ]);
    document['state'] = patched;
    _reshow();
  }

  /// Shows [operations] on the state until [dropWaiting] is called with [actionId].
  /// Throws [JsonPatchFailed] (showing nothing) when they do not apply to what is shown.
  void showWaiting(String actionId, List<Object?> operations) {
    final shown = applyJsonPatch(_shownState, operations);
    _waiting[actionId] = operations;
    _shownState = shown;
  }

  void dropWaiting(String actionId) {
    if (_waiting.remove(actionId) != null) _reshow();
  }

  void _reshow() {
    var shown = _document?['state'];
    for (final operations in _waiting.values) {
      try {
        shown = applyJsonPatch(shown, operations);
      } on JsonPatchFailed {
        // The runner's state moved on (the item is gone); its truth is shown instead.
        continue;
      }
    }
    _shownState = shown;
  }
}
