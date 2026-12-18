import 'package:flutter/widgets.dart';

import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import 'fold_toggle.dart';

const _edgeWidth = 2.0;
const _stepsPadding = EdgeInsets.fromLTRB(AioSpace.s12, AioSpace.s2, 0, AioSpace.s2);

/// The agent's steps folded under one summary line; the steps are its [children].
class AioSteps extends StatefulWidget {
  const AioSteps(this.props, {super.key, this.children = const [], this.initiallyOpen = false, this.statesController});

  final StepsProps props;
  final List<Widget> children;
  final bool initiallyOpen;
  final WidgetStatesController? statesController;

  @override
  State<AioSteps> createState() => _AioStepsState();
}

class _AioStepsState extends State<AioSteps> {
  late bool _isOpen = widget.initiallyOpen;

  void _toggle() => setState(() => _isOpen = !_isOpen);

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      spacing: AioSpace.s8,
      children: [
        FoldToggle(
          icon: 'done',
          label: widget.props.summary,
          labelStyle: AioType.s12Regular,
          isOpen: _isOpen,
          onPress: _toggle,
          statesController: widget.statesController,
        ),
        if (_isOpen)
          Container(
            padding: _stepsPadding,
            decoration: BoxDecoration(
              border: Border(
                left: BorderSide(color: colours.line, width: _edgeWidth),
              ),
            ),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              spacing: AioSpace.s6,
              children: widget.children,
            ),
          ),
      ],
    );
  }
}
