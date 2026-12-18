import 'package:flutter/widgets.dart';

import '../components/content/loading_rows.dart';
import '../components/feedback/notice.dart';
import '../protocol/catalog.g.dart';
import '../session/action_call.dart';
import '../session/client_session.dart';
import '../session/screen_model.dart';
import 'bindings.dart';
import 'element_builders.dart';
import 'element_context.dart';

const _screenOpenEvent = 'open';

/// One open screen, drawn from its document; until the runner has sent it, loading rows.
class ScreenView extends StatelessWidget {
  const ScreenView({
    super.key,
    required this.session,
    required this.screen,
    this.isEmbedded = false,
    this.hasShellHeader = false,
  });

  final ClientSession session;
  final String screen;
  final bool isEmbedded;

  /// The shell draws the screen's leading Header, so the screen leaves it out.
  final bool hasShellHeader;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: session,
      builder: (context, _) {
        final model = session.screen(screen);
        final root = model?.root;
        if (model == null || root == null) return const AioLoadingRows();
        _sendOpenOnce(model, root);
        return _DocumentBuilder(
          session: session,
          model: model,
          isEmbedded: isEmbedded,
          hasShellHeader: hasShellHeader,
        ).build(root);
      },
    );
  }

  /// The Screen element's `open` fires once per opening, after the screen is first drawn.
  void _sendOpenOnce(ScreenModel model, String root) {
    if (model.hasSentOpen) return;
    model.hasSentOpen = true;
    final handlers = model.elements[root]?['on'];
    final call = handlers is Map ? handlers[_screenOpenEvent] : null;
    if (call is! Map<String, dynamic>) return;
    final open = ActionCall.fromJson(call);
    WidgetsBinding.instance.addPostFrameCallback((_) => runCall(session, screen, open));
  }
}

/// Builds one document's elements from its root down.
class _DocumentBuilder {
  _DocumentBuilder({
    required this.session,
    required this.model,
    required this.isEmbedded,
    required this.hasShellHeader,
  });

  final ClientSession session;
  final ScreenModel model;
  final bool isEmbedded;
  final bool hasShellHeader;

  Widget build(String root) => _element(root, Bindings(state: model.state)) ?? const SizedBox.shrink();

  /// The element's widget, or null when `visible` hides it.
  Widget? _element(String id, Bindings bindings) {
    final element = model.elements[id];
    if (element is! Map<String, dynamic>) return _broken(id, 'no such element');
    final type = element['type'];
    try {
      if (element.containsKey('visible') && resolveBound(element['visible'], bindings) != true) return null;
      final builder = elementBuilders[type];
      if (builder == null) return KeyedSubtree(key: ValueKey(id), child: const _UpdateNotice());
      final context = ElementContext(
        session: session,
        screen: model.screen,
        id: id,
        element: element,
        bindings: bindings,
        buildChild: _element,
        elementNamed: (other) => switch (model.elements[other]) {
          final Map<String, dynamic> found => found,
          _ => null,
        },
        isEmbedded: isEmbedded,
        hasShellHeader: hasShellHeader,
        embedScreen: (screen) => EmbeddedScreen(session: session, screen: screen),
      );
      return KeyedSubtree(key: ValueKey(id), child: builder(context));
    } on TypeError {
      return _broken(id, 'its props do not match catalog 1 for $type');
    } on NoSuchMethodError {
      return _broken(id, 'a required prop of $type is missing');
    } on FormatException catch (error) {
      return _broken(id, error.message);
    }
  }

  /// A broken element costs only its own place on the screen; the log names it, never its content.
  Widget _broken(String id, String reason) {
    debugPrint('screen ${model.screen}: element "$id" not drawn: $reason');
    return KeyedSubtree(key: ValueKey(id), child: const _BrokenNotice());
  }
}

/// Another screen inside this one (Embed), kept open with the runner while it is shown.
class EmbeddedScreen extends StatefulWidget {
  const EmbeddedScreen({super.key, required this.session, required this.screen});

  final ClientSession session;
  final String screen;

  @override
  State<EmbeddedScreen> createState() => _EmbeddedScreenState();
}

class _EmbeddedScreenState extends State<EmbeddedScreen> {
  @override
  void initState() {
    super.initState();
    widget.session.hold(widget.screen);
  }

  @override
  void didUpdateWidget(EmbeddedScreen old) {
    super.didUpdateWidget(old);
    if (old.screen == widget.screen) return;
    widget.session.hold(widget.screen);
    old.session.release(old.screen);
  }

  @override
  void dispose() {
    widget.session.release(widget.screen);
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => ScreenView(session: widget.session, screen: widget.screen, isEmbedded: true);
}

/// What an element type this client does not know draws (Rule 9's fallback, client side).
class _UpdateNotice extends StatelessWidget {
  const _UpdateNotice();

  @override
  Widget build(BuildContext context) => AioNotice(
    NoticeProps(tone: NoticeTone.INFO, title: 'Update AIO to see this', text: 'This part needs a newer AIO.'),
  );
}

class _BrokenNotice extends StatelessWidget {
  const _BrokenNotice();

  @override
  Widget build(BuildContext context) => AioNotice(
    NoticeProps(tone: NoticeTone.ERROR, title: 'This part could not be shown', text: 'The app sent something AIO cannot read.'),
  );
}
