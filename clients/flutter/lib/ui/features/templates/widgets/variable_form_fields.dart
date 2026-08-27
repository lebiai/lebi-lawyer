import 'package:flutter/material.dart';

import 'package:hermes_app/data/models/template.dart';
import 'package:hermes_app/ui/theme/app_dimensions.dart';

/// Auto‑generates form fields from a list of [VariableDef] entries.
///
/// Returns a [Map<String, String>] of name→value when the form is submitted
/// or an explicit [values] snapshot can be captured via the [values] getter.
class VariableFormFields extends StatefulWidget {
  const VariableFormFields({
    super.key,
    required this.variables,
    this.onChanged,
  });

  final List<VariableDef> variables;
  final ValueChanged<Map<String, String>>? onChanged;

  @override
  State<VariableFormFields> createState() => VariableFormFieldsState();
}

class VariableFormFieldsState extends State<VariableFormFields> {
  final _controllers = <String, TextEditingController>{};
  final _dropdownValues = <String, String>{};

  @override
  void initState() {
    super.initState();
    _initControllers();
  }

  @override
  void didUpdateWidget(VariableFormFields oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.variables != widget.variables) {
      _disposeControllers();
      _initControllers();
    }
  }

  @override
  void dispose() {
    _disposeControllers();
    super.dispose();
  }

  void _initControllers() {
    for (final v in widget.variables) {
      if (v.varType == 'select') {
        _dropdownValues[v.name] =
            v.defaultValue ?? (v.options.isNotEmpty ? v.options.first : '');
      } else {
        _controllers[v.name] =
            TextEditingController(text: v.defaultValue ?? '');
      }
    }
  }

  void _disposeControllers() {
    for (final c in _controllers.values) {
      c.dispose();
    }
    _controllers.clear();
  }

  /// Returns the current values of all fields.
  Map<String, String> get values {
    final result = <String, String>{};
    for (final v in widget.variables) {
      if (v.varType == 'select') {
        result[v.name] = _dropdownValues[v.name] ?? '';
      } else {
        result[v.name] = _controllers[v.name]?.text ?? '';
      }
    }
    return result;
  }

  void _notify() {
    widget.onChanged?.call(values);
  }

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;

    if (widget.variables.isEmpty) {
      return Padding(
        padding: const EdgeInsets.symmetric(vertical: HermesSpacing.lg),
        child: Center(
          child: Text('此模板没有需要填写的变量',
              style: TextStyle(
                  fontSize: 13, color: scheme.onSurfaceVariant)),
        ),
      );
    }

    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text('填写变量',
            style: TextStyle(
                fontSize: 14,
                fontWeight: FontWeight.w600,
                color: scheme.onSurface)),
        const SizedBox(height: HermesSpacing.md),
        ...widget.variables.map((v) => _buildField(v, scheme)),
      ],
    );
  }

  Widget _buildField(VariableDef v, ColorScheme scheme) {
    return Padding(
      padding: const EdgeInsets.only(bottom: HermesSpacing.md),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Row(
            children: [
              Text(
                v.label,
                style: const TextStyle(
                    fontSize: 13, fontWeight: FontWeight.w500),
              ),
              if (v.required)
                Text(' *',
                    style: TextStyle(
                        color: scheme.error,
                        fontSize: 13,
                        fontWeight: FontWeight.w500)),
            ],
          ),
          if (v.description != null && v.description!.isNotEmpty) ...[
            const SizedBox(height: 2),
            Text(v.description!,
                style: TextStyle(
                    fontSize: 11, color: scheme.onSurfaceVariant)),
          ],
          const SizedBox(height: 6),
          if (v.varType == 'select')
            _buildDropdown(v)
          else if (v.varType == 'markdown')
            _buildMarkdownField(v)
          else
            _buildTextField(v),
        ],
      ),
    );
  }

  Widget _buildTextField(VariableDef v) {
    return TextField(
      controller: _controllers[v.name],
      decoration: InputDecoration(
        hintText: '请输入${v.label}…',
        isDense: true,
        contentPadding:
            const EdgeInsets.symmetric(horizontal: 12, vertical: 10),
      ),
      onChanged: (_) => _notify(),
    );
  }

  Widget _buildMarkdownField(VariableDef v) {
    return TextField(
      controller: _controllers[v.name],
      maxLines: 5,
      decoration: InputDecoration(
        hintText: '请输入${v.label}（支持 Markdown）…',
        alignLabelWithHint: true,
        contentPadding:
            const EdgeInsets.symmetric(horizontal: 12, vertical: 10),
      ),
      onChanged: (_) => _notify(),
    );
  }

  Widget _buildDropdown(VariableDef v) {
    return DropdownButtonFormField<String>(
      value: _dropdownValues[v.name],
      decoration: const InputDecoration(
        isDense: true,
        contentPadding:
            EdgeInsets.symmetric(horizontal: 12, vertical: 10),
      ),
      items: v.options
          .map((o) => DropdownMenuItem(value: o, child: Text(o)))
          .toList(),
      onChanged: (val) {
        setState(() {
          _dropdownValues[v.name] = val ?? '';
        });
        _notify();
      },
    );
  }
}
