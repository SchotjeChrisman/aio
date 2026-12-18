import 'package:flutter/widgets.dart';

import '../../design/icons.dart';
import '../../design/theme.dart';
import '../../design/tokens.g.dart';
import '../../protocol/catalog.g.dart';
import '../actions/button.dart';

const _padding = EdgeInsets.fromLTRB(AioSpace.s14, AioSpace.s12, AioSpace.s14, AioSpace.s14);
const _edgeWidth = 1.5;
const _markIconSize = 12.0;
const _resultIconSize = 14.0;
const _fieldLabelWidth = 56.0;
const _fieldVerticalPadding = 5.0;
const _fieldValueMaxLines = 3;

// The runner's guarantees, so the client's own text: no screen can change them.
const _mark = 'Prepared by AIO, runs only when you confirm';
const _cancelLabel = 'Cancel';
const _cancelledResult = 'Cancelled, nothing was changed';

/// A change the agent prepared. Waiting, it sends `cancel` or `confirm`; done, it shows
/// its result; cancelled, it says nothing was changed.
class AioConfirmCard extends StatelessWidget {
  const AioConfirmCard(this.props, {super.key, this.onCancel, this.onConfirm});

  final ConfirmCardProps props;
  final VoidCallback? onCancel;
  final VoidCallback? onConfirm;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    final waiting = props.state == ConfirmState.WAITING;
    return Container(
      width: double.infinity,
      padding: _padding,
      decoration: BoxDecoration(
        color: colours.field,
        borderRadius: BorderRadius.circular(AioRadius.s10),
        border: Border.all(color: waiting ? colours.text : colours.line, width: _edgeWidth),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        spacing: AioSpace.s10,
        children: [
          Row(
            spacing: AioSpace.s6,
            children: [
              AioIcon('locked', size: _markIconSize, colour: colours.muted),
              Text(_mark, style: AioType.s11SemiBold.copyWith(color: colours.muted)),
            ],
          ),
          Text(
            props.title,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: AioType.s15Bold.copyWith(color: colours.text),
          ),
          Column(children: [for (final field in props.fields) _Field(field)]),
          ?_outcome(colours),
        ],
      ),
    );
  }

  Widget? _outcome(AioColours colours) {
    final result = props.result;
    return switch (props.state) {
      ConfirmState.WAITING => _buttons(),
      ConfirmState.DONE => result == null ? null : _Result(icon: 'success', text: result, colour: colours.text),
      ConfirmState.CANCELLED => _Result(icon: 'close', text: _cancelledResult, colour: colours.muted),
    };
  }

  Widget _buttons() {
    final destructive = props.destructive ?? false;
    return Row(
      mainAxisAlignment: MainAxisAlignment.end,
      crossAxisAlignment: CrossAxisAlignment.start,
      spacing: AioSpace.s8,
      children: [
        AioButton(
          ButtonProps(kind: ButtonKind.SECONDARY, label: _cancelLabel),
          onPress: onCancel,
        ),
        AioButton(
          ButtonProps(
            kind: destructive ? ButtonKind.DESTRUCTIVE : ButtonKind.PRIMARY,
            label: props.confirmLabel,
            icon: props.confirmIcon,
          ),
          onPress: onConfirm,
        ),
      ],
    );
  }
}

class _Field extends StatelessWidget {
  const _Field(this.field);

  final LabelledValue field;

  @override
  Widget build(BuildContext context) {
    final colours = AioTheme.of(context);
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: _fieldVerticalPadding),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        spacing: AioSpace.s10,
        children: [
          SizedBox(
            width: _fieldLabelWidth,
            child: Text(field.label, style: AioType.s12Regular.copyWith(color: colours.muted)),
          ),
          Expanded(
            child: Text(
              field.value,
              maxLines: _fieldValueMaxLines,
              overflow: TextOverflow.ellipsis,
              style: AioType.s13Regular.copyWith(color: colours.text),
            ),
          ),
        ],
      ),
    );
  }
}

class _Result extends StatelessWidget {
  const _Result({required this.icon, required this.text, required this.colour});

  final String icon;
  final String text;
  final Color colour;

  @override
  Widget build(BuildContext context) {
    return Row(
      spacing: AioSpace.s6,
      children: [
        AioIcon(icon, size: _resultIconSize, colour: colour),
        Flexible(
          child: Text(text, style: AioType.s12SemiBold.copyWith(color: colour)),
        ),
      ],
    );
  }
}
