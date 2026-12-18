import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import '../actions/link_chip.dart';

const _padding = EdgeInsets.fromLTRB(AioSpace.s14, AioSpace.s10, AioSpace.s14, AioSpace.s12);

/// Stated by the client, never by the screen, so an agent cannot pass its screen off as AIO's own.
const _shownByTheAgent = 'Shown by the agent';

/// A screen the agent drew, framed as the agent's; its content is its [children] and
/// [AgentScreenProps.openLabel] ("Open in Calendar") sends `open`.
class AioAgentScreen extends StatelessWidget {
  const AioAgentScreen(this.props, {super.key, this.children = const [], this.onOpen});

  final AgentScreenProps props;
  final List<Widget> children;
  final VoidCallback? onOpen;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final openLabel = props.openLabel;
    return Container(
      padding: _padding,
      decoration: BoxDecoration(
        color: colours.surface,
        borderRadius: BorderRadius.circular(AioRadius.s10),
        border: Border.all(color: colours.line),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        spacing: AioSpace.s8,
        children: [
          Text(_shownByTheAgent, style: AioType.s11SemiBold.copyWith(color: colours.muted)),
          Text(
            props.title,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: AioType.s14Bold.copyWith(color: colours.text),
          ),
          ...children,
          if (openLabel != null)
            Align(
              alignment: Alignment.centerLeft,
              child: AioLinkChip(LinkChipProps(label: openLabel), onPress: onOpen),
            ),
        ],
      ),
    );
  }
}
