import 'dart:async';

import 'package:flutter/foundation.dart';

import '../json/json_patch.dart';
import '../link/runner_link.dart';
import '../protocol/link.g.dart';
import 'action_call.dart';
import 'navigation.dart';
import 'screen_model.dart';

const toastLife = Duration(seconds: 4);
const notConnectedReason = 'AIO is not connected, so nothing was changed.';
const _noReasonGiven = 'It could not be done.';

/// The client's side of the link: the apps, the screens it keeps open with their copies,
/// where the user is, and the actions waiting for a result.
class ClientSession extends ChangeNotifier {
  ClientSession({required this.link, required this.newActionId}) {
    _messages = link.messages.listen(_receive);
  }

  final RunnerLink link;

  /// Makes the id of each action (UUIDv7), kept outside so tests can name them.
  final String Function() newActionId;

  final navigation = Navigation();
  late final StreamSubscription<Object> _messages;
  final _screens = <String, ScreenModel>{};
  final _holders = <String, int>{};

  /// Actions sent and not yet answered, by id, as sent: sent again with the same id after
  /// a reconnect, so the runner answers each once (Rule 5).
  final _unanswered = <String, Map<String, dynamic>>{};
  Timer? _toastTimer;

  List<AppEntry> apps = const [];

  /// The text of the Toast shown now, if any.
  String? toast;

  ScreenModel? screen(String screen) => _screens[screen];

  AppEntry? get openApp => apps.where((app) => app.name == navigation.openApp).firstOrNull;

  void showHome() => _navigate(navigation.showHome);

  void showApp(AppEntry app) => _navigate(() => navigation.showApp(app.name, start: app.start));

  /// Runs what an element's event names, its params already resolved: `navigate` and
  /// `back` here, any other action at the runner.
  void run(String screen, ActionCall call) {
    switch (call.action) {
      case navigateAction:
        _openScreen(call.params['screen'] as String, from: screen);
      case backAction:
        goBack();
      default:
        _sendAction(screen, call);
    }
  }

  void goBack() => _navigate(navigation.pop);

  /// A Header's or Breadcrumbs' earlier place: the trail ends at the screen before the
  /// open one, so place [index] of [trailLength] is that many screens down the stack.
  void openTrailPlace(int index, int trailLength) {
    final stackIndex = navigation.openStack.length - 1 - (trailLength - index);
    _navigate(() => navigation.popTo(stackIndex));
  }

  /// Writes the user's input into [screen]'s state (`$bindState`).
  void writeInput(String screen, String pointer, Object? value) {
    _screens[screen]?.writeState(pointer, value);
    notifyListeners();
  }

  /// Keeps [screen] open with the runner until as many [release]s: one hold per stack
  /// entry or Embed that shows it.
  void hold(String screen) {
    final holders = (_holders[screen] ?? 0) + 1;
    _holders[screen] = holders;
    if (holders > 1) return;
    _screens[screen] = ScreenModel(screen);
    link.send('open', OpenMessage(screen: screen).toJson());
  }

  void release(String screen) {
    final holders = (_holders[screen] ?? 0) - 1;
    if (holders > 0) {
      _holders[screen] = holders;
      return;
    }
    _holders.remove(screen);
    _screens.remove(screen);
    link.send('close', CloseMessage(screen: screen).toJson());
  }

  @override
  void dispose() {
    unawaited(_messages.cancel());
    _toastTimer?.cancel();
    super.dispose();
  }

  /// Opens [screen] above the screen it was opened [from], so a row of the desktop's list
  /// pane replaces the reading pane instead of stacking on it.
  void _openScreen(String screen, {required String from}) {
    final app = _appOf(screen) ?? openApp;
    if (app == null) {
      debugPrint('session: no app shows "$screen"');
      return;
    }
    _navigate(() => navigation.push(app.name, screen, start: app.start, above: from));
  }

  /// The app whose screens share [screen]'s first part ("mail" of "mail/thread/42").
  AppEntry? _appOf(String screen) {
    final prefix = '${screen.split('/').first}/';
    return apps.where((app) => app.start.startsWith(prefix)).firstOrNull;
  }

  void _navigate(void Function() change) {
    final before = navigation.allScreens;
    change();
    final after = navigation.allScreens;
    after.difference(before).forEach(hold);
    before.difference(after).forEach(release);
    notifyListeners();
  }

  void _sendAction(String screen, ActionCall call) {
    final id = newActionId();
    final model = _screens[screen];
    if (model != null && call.optimistic.isNotEmpty) {
      try {
        model.showWaiting(id, call.optimistic);
      } on JsonPatchFailed catch (failure) {
        debugPrint('session: "${call.action}" shows no instant result: $failure');
      }
    }
    final message = ActionMessage(action: call.action, id: id, params: call.params, screen: screen).toJson()
      ..remove('base');
    if (!link.send('action', message)) {
      model?.dropWaiting(id);
      _showToast(notConnectedReason);
      return;
    }
    _unanswered[id] = message;
    notifyListeners();
  }

  void _receive(Object message) {
    switch (message) {
      case WelcomeMessage(refused: final refused) when refused != true:
        _reopen();
      case AppsMessage(:final apps):
        _receiveApps(apps);
      case ScreenMessage(:final Map<String, dynamic> document):
        _receiveScreen(document);
      case ScreenMessage():
        debugPrint('session: dropped a screen message without a document object');
      case PatchMessage():
        _receivePatch(message);
      case ResultMessage():
        _receiveResult(message);
    }
    notifyListeners();
  }

  /// After a reconnect the runner knows nothing of this client: open every held screen
  /// again and repeat every unanswered action under its own id.
  void _reopen() {
    for (final screen in _holders.keys) {
      link.send('open', OpenMessage(screen: screen).toJson());
    }
    for (final action in _unanswered.values) {
      link.send('action', action);
    }
  }

  void _receiveApps(List<AppEntry> received) {
    apps = received;
    _navigate(() => navigation.keepOnly({for (final app in received) app.name}));
  }

  void _receiveScreen(Map<String, dynamic> document) {
    _screens[document['screen']]?.replaceDocument(document);
  }

  /// A patch must start from the version held; otherwise the screen is asked for whole.
  void _receivePatch(PatchMessage patch) {
    final model = _screens[patch.screen];
    if (model == null) return;
    if (model.version == patch.from) {
      try {
        model.applyPatch(patch.operations, to: patch.to);
        return;
      } on JsonPatchFailed catch (failure) {
        debugPrint('session: patch for "${patch.screen}" did not apply: $failure');
      }
    }
    link.send('close', CloseMessage(screen: patch.screen).toJson());
    link.send('open', OpenMessage(screen: patch.screen).toJson());
  }

  void _receiveResult(ResultMessage result) {
    final sent = _unanswered.remove(result.id);
    if (sent == null) return;
    _screens[sent['screen']]?.dropWaiting(result.id);
    if (result.status == ActionStatus.REFUSED || result.status == ActionStatus.FAILED) {
      _showToast(result.reason ?? _noReasonGiven);
    }
  }

  void _showToast(String text) {
    toast = text;
    _toastTimer?.cancel();
    _toastTimer = Timer(toastLife, () {
      toast = null;
      notifyListeners();
    });
    notifyListeners();
  }
}
