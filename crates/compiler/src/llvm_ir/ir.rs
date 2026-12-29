//! Typed textual LLVM IR model and printer (D108).
//!
//! Lowering builds `Module` values from structured MIR and prints them with
//! `Module::print`. The model only covers the textual IR surface Octo emits;
//! it is deliberately not an LLVM parser or a C-API wrapper.

use std::fmt::{self, Write as _};

/// An LLVM type in textual IR form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Type {
    Void,
    I1,
    I8,
    I32,
    I64,
    Ptr,
    /// A named type reference such as `%T.Str` or `%T.COptionList`.
    Named(String),
    /// A literal struct type such as `{ i64, i1 }`.
    Struct(Vec<Type>),
    /// A literal array type such as `[5 x i8]`.
    Array(usize, Box<Type>),
    /// A fixed-width LLVM vector type such as `<4 x i64>` (D112 SIMD
    /// foundation). Vectors are value types; lane comparison uses `Icmp`
    /// and lane access uses `ExtractElement`/`InsertElement`.
    #[allow(dead_code)]
    Vector(u32, Box<Type>),
}

impl Type {
    pub fn named(name: impl Into<String>) -> Self {
        Type::Named(name.into())
    }

    pub fn array(len: usize, elem: Type) -> Self {
        Type::Array(len, Box::new(elem))
    }

    #[allow(dead_code)]
    pub fn vector(lanes: u32, elem: Type) -> Self {
        Type::Vector(lanes, Box::new(elem))
    }
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Type::Void => f.write_str("void"),
            Type::I1 => f.write_str("i1"),
            Type::I8 => f.write_str("i8"),
            Type::I32 => f.write_str("i32"),
            Type::I64 => f.write_str("i64"),
            Type::Ptr => f.write_str("ptr"),
            Type::Named(name) => f.write_str(name),
            Type::Struct(fields) if fields.is_empty() => f.write_str("{}"),
            Type::Struct(fields) => {
                f.write_str("{ ")?;
                for (index, field) in fields.iter().enumerate() {
                    if index > 0 {
                        f.write_str(", ")?;
                    }
                    write!(f, "{field}")?;
                }
                f.write_str(" }")
            }
            Type::Array(len, elem) => write!(f, "[{len} x {elem}]"),
            Type::Vector(lanes, elem) => write!(f, "<{lanes} x {elem}>"),
        }
    }
}

impl From<String> for Type {
    fn from(value: String) -> Self {
        Type::from(value.as_str())
    }
}

impl From<&str> for Type {
    fn from(value: &str) -> Self {
        if let Some(inner) = value.strip_prefix('<').and_then(|v| v.strip_suffix('>'))
            && let Some((lanes, elem)) = inner.split_once(" x ")
            && let Ok(lanes) = lanes.parse::<u32>()
        {
            return Type::vector(lanes, Type::from(elem));
        }
        match value {
            "void" => Type::Void,
            "i1" => Type::I1,
            "i8" => Type::I8,
            "i32" => Type::I32,
            "i64" => Type::I64,
            "ptr" => Type::Ptr,
            other => {
                if let Some(body) = other
                    .strip_prefix("%T.")
                    .or_else(|| other.strip_prefix('%').map(|_| other))
                {
                    let _ = body;
                    Type::Named(other.to_string())
                } else {
                    Type::Named(other.to_string())
                }
            }
        }
    }
}

/// An LLVM value operand: a typed reference or literal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    /// `%name` local/temporary reference.
    Local(String),
    /// `@name` global symbol reference.
    Global(String),
    Int(i64),
    Bool(bool),
    Null,
    Undef,
    ZeroInitializer,
    /// Fallback operand text that is not one of the structured forms.
    Raw(String),
}

impl Value {
    pub fn local(name: impl Into<String>) -> Self {
        let name = name.into();
        if name.starts_with('%') {
            Value::Local(name)
        } else {
            Value::Local(format!("%{name}"))
        }
    }

    pub fn global(name: impl Into<String>) -> Self {
        let name = name.into();
        if name.starts_with('@') {
            Value::Global(name)
        } else {
            Value::Global(format!("@{name}"))
        }
    }

    pub fn int(value: i64) -> Self {
        Value::Int(value)
    }

    pub fn bool(value: bool) -> Self {
        Value::Bool(value)
    }
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Value::Local(name) | Value::Global(name) => f.write_str(name),
            Value::Int(value) => write!(f, "{value}"),
            Value::Bool(value) => write!(f, "{}", if *value { "true" } else { "false" }),
            Value::Null => f.write_str("null"),
            Value::Undef => f.write_str("undef"),
            Value::ZeroInitializer => f.write_str("zeroinitializer"),
            Value::Raw(text) => f.write_str(text),
        }
    }
}

impl From<&str> for Value {
    fn from(text: &str) -> Self {
        if let Some(rest) = text.strip_prefix('%') {
            return Value::Local(format!("%{rest}"));
        }
        if text.starts_with('@') {
            return Value::Global(text.to_string());
        }
        match text {
            "null" => return Value::Null,
            "undef" => return Value::Undef,
            "zeroinitializer" => return Value::ZeroInitializer,
            "true" => return Value::Bool(true),
            "false" => return Value::Bool(false),
            _ => {}
        }
        if let Ok(value) = text.parse::<i64>() {
            return Value::Int(value);
        }
        Value::Raw(text.to_string())
    }
}

impl From<String> for Value {
    fn from(text: String) -> Self {
        Value::from(text.as_str())
    }
}

impl From<&String> for Value {
    fn from(text: &String) -> Self {
        Value::from(text.as_str())
    }
}

impl From<u32> for Value {
    fn from(value: u32) -> Self {
        Value::Int(i64::from(value))
    }
}

impl From<usize> for Value {
    fn from(value: usize) -> Self {
        Value::Int(value as i64)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Linkage {
    External,
    Internal,
    Private,
    Appending,
}

impl fmt::Display for Linkage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Linkage::External => Ok(()),
            Linkage::Internal => f.write_str("internal "),
            Linkage::Private => f.write_str("private "),
            Linkage::Appending => f.write_str("appending "),
        }
    }
}

/// A return type, optionally carrying the `zeroext` return attribute.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetType {
    pub ty: Type,
    pub zeroext: bool,
}

impl RetType {
    pub fn plain(ty: impl Into<Type>) -> Self {
        RetType {
            ty: ty.into(),
            zeroext: false,
        }
    }

    pub fn zeroext_i1() -> Self {
        RetType {
            ty: Type::I1,
            zeroext: true,
        }
    }
}

impl fmt::Display for RetType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.zeroext {
            f.write_str("zeroext ")?;
        }
        write!(f, "{}", self.ty)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParamKind {
    Normal,
    SRet(Type),
    ByVal(Type),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Param {
    pub ty: Type,
    pub zeroext: bool,
    pub kind: ParamKind,
    pub align: Option<u32>,
    pub name: Option<String>,
}

impl Param {
    pub fn unnamed(ty: impl Into<Type>) -> Self {
        Param {
            ty: ty.into(),
            zeroext: false,
            kind: ParamKind::Normal,
            align: None,
            name: None,
        }
    }

    pub fn named(ty: impl Into<Type>, name: impl Into<String>) -> Self {
        Param {
            ty: ty.into(),
            zeroext: false,
            kind: ParamKind::Normal,
            align: None,
            name: Some(name.into()),
        }
    }

    pub fn zeroext(mut self) -> Self {
        self.zeroext = true;
        self
    }

    pub fn sret(inner: impl Into<Type>) -> Self {
        Param {
            ty: Type::Ptr,
            zeroext: false,
            kind: ParamKind::SRet(inner.into()),
            align: Some(8),
            name: None,
        }
    }

    pub fn byval(inner: impl Into<Type>) -> Self {
        Param {
            ty: Type::Ptr,
            zeroext: false,
            kind: ParamKind::ByVal(inner.into()),
            align: Some(8),
            name: None,
        }
    }

    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }
}

impl fmt::Display for Param {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.kind {
            ParamKind::Normal => {
                write!(f, "{}", self.ty)?;
                if self.zeroext {
                    f.write_str(" zeroext")?;
                }
            }
            ParamKind::SRet(inner) => write!(f, "ptr sret({inner})")?,
            ParamKind::ByVal(inner) => write!(f, "ptr byval({inner})")?,
        }
        if let Some(align) = self.align {
            write!(f, " align {align}")?;
        }
        if let Some(name) = &self.name {
            write!(f, " {name}")?;
        }
        Ok(())
    }
}

/// Call-argument attributes and type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CallArgKind {
    Normal,
    ZeroExt,
    SRet(Type),
    ByVal(Type),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallArg {
    pub ty: Type,
    pub value: Value,
    pub kind: CallArgKind,
}

impl CallArg {
    pub fn new(ty: impl Into<Type>, value: impl Into<Value>) -> Self {
        CallArg {
            ty: ty.into(),
            value: value.into(),
            kind: CallArgKind::Normal,
        }
    }

    pub fn zeroext(ty: impl Into<Type>, value: impl Into<Value>) -> Self {
        CallArg {
            ty: ty.into(),
            value: value.into(),
            kind: CallArgKind::ZeroExt,
        }
    }

    pub fn sret(inner: impl Into<Type>, value: impl Into<Value>) -> Self {
        CallArg {
            ty: Type::Ptr,
            value: value.into(),
            kind: CallArgKind::SRet(inner.into()),
        }
    }

    pub fn byval(inner: impl Into<Type>, value: impl Into<Value>) -> Self {
        CallArg {
            ty: Type::Ptr,
            value: value.into(),
            kind: CallArgKind::ByVal(inner.into()),
        }
    }
}

impl fmt::Display for CallArg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.kind {
            CallArgKind::Normal => write!(f, "{} {}", self.ty, self.value),
            CallArgKind::ZeroExt => write!(f, "{} zeroext {}", self.ty, self.value),
            CallArgKind::SRet(inner) => write!(f, "ptr sret({inner}) align 8 {}", self.value),
            CallArgKind::ByVal(inner) => write!(f, "ptr byval({inner}) align 8 {}", self.value),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FunctionAttr {
    NoReturn,
    WasmExportName(String),
}

impl fmt::Display for FunctionAttr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FunctionAttr::NoReturn => f.write_str(" noreturn"),
            FunctionAttr::WasmExportName(name) => {
                write!(f, " \"wasm-export-name\"=\"{name}\"")
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamedType {
    pub name: String,
    pub body: Type,
}

impl NamedType {
    pub fn new(name: impl Into<String>, body: Type) -> Self {
        NamedType {
            name: name.into(),
            body,
        }
    }
}

impl fmt::Display for NamedType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{} = type {}", self.name, self.body)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Const {
    ZeroInitializer,
    CString(Vec<u8>),
    Aggregate(Vec<(Type, Const)>),
    Array(Vec<(Type, Const)>),
    Int(i64),
    Bool(bool),
    GlobalRef(String),
}

impl Const {
    pub fn string_initializer(bytes: &[u8]) -> Self {
        if bytes.is_empty() {
            Const::ZeroInitializer
        } else {
            Const::CString(bytes.to_vec())
        }
    }
}

impl fmt::Display for Const {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Const::ZeroInitializer => f.write_str("zeroinitializer"),
            Const::CString(bytes) => {
                f.write_str("c\"")?;
                for byte in bytes {
                    if (0x20..=0x7e).contains(byte) && *byte != b'"' && *byte != b'\\' {
                        f.write_str(&(*byte as char).to_string())?;
                    } else {
                        write!(f, "\\{byte:02X}")?;
                    }
                }
                f.write_str("\"")
            }
            Const::Aggregate(fields) if fields.is_empty() => f.write_str("{}"),
            Const::Aggregate(fields) => {
                f.write_str("{ ")?;
                for (index, (ty, value)) in fields.iter().enumerate() {
                    if index > 0 {
                        f.write_str(", ")?;
                    }
                    write!(f, "{ty} {value}")?;
                }
                f.write_str(" }")
            }
            Const::Array(fields) => {
                f.write_str("[")?;
                for (index, (ty, value)) in fields.iter().enumerate() {
                    if index > 0 {
                        f.write_str(", ")?;
                    }
                    write!(f, "{ty} {value}")?;
                }
                f.write_str("]")
            }
            Const::Int(value) => write!(f, "{value}"),
            Const::Bool(value) => write!(f, "{}", if *value { "true" } else { "false" }),
            Const::GlobalRef(name) => f.write_str(name),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Global {
    pub name: String,
    pub linkage: Linkage,
    pub unnamed_addr: bool,
    pub constant: bool,
    pub ty: Type,
    pub init: Const,
    pub align: Option<u32>,
    pub section: Option<String>,
}

impl Global {
    pub fn private_constant(
        name: impl Into<String>,
        ty: Type,
        init: Const,
        align: Option<u32>,
    ) -> Self {
        Global {
            name: name.into(),
            linkage: Linkage::Private,
            unnamed_addr: true,
            constant: true,
            ty,
            init,
            align,
            section: None,
        }
    }

    pub fn appending_global(
        name: impl Into<String>,
        ty: Type,
        init: Const,
        section: impl Into<String>,
    ) -> Self {
        Global {
            name: name.into(),
            linkage: Linkage::Appending,
            unnamed_addr: false,
            constant: false,
            ty,
            init,
            align: None,
            section: Some(section.into()),
        }
    }
}

impl fmt::Display for Global {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} = {}", self.name, self.linkage)?;
        if self.unnamed_addr {
            f.write_str("unnamed_addr ")?;
        }
        f.write_str(if self.constant {
            "constant "
        } else {
            "global "
        })?;
        write!(f, "{} {}", self.ty, self.init)?;
        if let Some(align) = self.align {
            write!(f, ", align {align}")?;
        }
        if let Some(section) = &self.section {
            write!(f, ", section \"{section}\"")?;
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Declaration {
    pub ret: RetType,
    pub name: String,
    pub params: Vec<Param>,
    pub attrs: Vec<FunctionAttr>,
}

impl Declaration {
    pub fn new(name: impl Into<String>, ret: RetType, params: Vec<Param>) -> Self {
        Declaration {
            ret,
            name: name.into(),
            params,
            attrs: Vec::new(),
        }
    }
}

impl fmt::Display for Declaration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "declare {} {}(", self.ret, self.name)?;
        for (index, param) in self.params.iter().enumerate() {
            if index > 0 {
                f.write_str(", ")?;
            }
            write!(f, "{param}")?;
        }
        f.write_str(")")?;
        for attr in &self.attrs {
            write!(f, "{attr}")?;
        }
        writeln!(f)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    SDiv,
    SRem,
    And,
    Or,
    Xor,
    Shl,
    LShr,
    AShr,
}

impl fmt::Display for BinaryOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            BinaryOp::Add => "add",
            BinaryOp::Sub => "sub",
            BinaryOp::Mul => "mul",
            BinaryOp::SDiv => "sdiv",
            BinaryOp::SRem => "srem",
            BinaryOp::And => "and",
            BinaryOp::Or => "or",
            BinaryOp::Xor => "xor",
            BinaryOp::Shl => "shl",
            BinaryOp::LShr => "lshr",
            BinaryOp::AShr => "ashr",
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CmpPred {
    Eq,
    Ne,
    Slt,
    Sle,
    Sgt,
    Sge,
    Ult,
}

impl fmt::Display for CmpPred {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            CmpPred::Eq => "eq",
            CmpPred::Ne => "ne",
            CmpPred::Slt => "slt",
            CmpPred::Sle => "sle",
            CmpPred::Sgt => "sgt",
            CmpPred::Sge => "sge",
            CmpPred::Ult => "ult",
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Instruction {
    Alloca {
        result: String,
        ty: Type,
        align: Option<u32>,
    },
    Load {
        result: String,
        ty: Type,
        ptr: Value,
        align: Option<u32>,
    },
    Store {
        ty: Type,
        value: Value,
        ptr: Value,
        align: Option<u32>,
    },
    Binary {
        result: String,
        op: BinaryOp,
        ty: Type,
        lhs: Value,
        rhs: Value,
    },
    Icmp {
        result: String,
        pred: CmpPred,
        ty: Type,
        lhs: Value,
        rhs: Value,
    },
    Call {
        result: Option<String>,
        ret: RetType,
        callee: Value,
        args: Vec<CallArg>,
    },
    Ret {
        ty: Type,
        value: Option<Value>,
    },
    Br {
        target: String,
    },
    CondBr {
        cond: Value,
        then_label: String,
        else_label: String,
    },
    Phi {
        result: String,
        ty: Type,
        incoming: Vec<(Value, String)>,
    },
    ExtractValue {
        result: String,
        aggregate_ty: Type,
        aggregate: Value,
        indices: Vec<u32>,
    },
    InsertValue {
        result: String,
        aggregate_ty: Type,
        aggregate: Value,
        element_ty: Type,
        element: Value,
        index: u32,
    },
    Gep {
        result: String,
        base_ty: Type,
        base: Value,
        indices: Vec<(Type, Value)>,
    },
    Select {
        result: String,
        cond_ty: Type,
        cond: Value,
        ty: Type,
        true_value: Value,
        false_value: Value,
    },
    Zext {
        result: String,
        from: Type,
        value: Value,
        to: Type,
    },
    PtrToInt {
        result: String,
        ptr: Value,
        to: Type,
    },
    IntToPtr {
        result: String,
        value: Value,
        to: Type,
    },
    /// `extractelement <N x T> %vec, i32 <index>` (D112 SIMD foundation).
    #[allow(dead_code)]
    ExtractElement {
        result: String,
        vector_ty: Type,
        vector: Value,
        index: Value,
    },
    /// `insertelement <N x T> %vec, T %value, i32 <index>` (D112).
    #[allow(dead_code)]
    InsertElement {
        result: String,
        vector_ty: Type,
        vector: Value,
        element_ty: Type,
        element: Value,
        index: Value,
    },
    /// `trunc <from> %value to <to>` (D114).
    #[allow(dead_code)]
    Trunc {
        result: String,
        from: Type,
        value: Value,
        to: Type,
    },
    Unreachable,
}

impl Instruction {
    pub fn alloca(result: impl Into<String>, ty: impl Into<Type>) -> Self {
        Instruction::Alloca {
            result: result.into(),
            ty: ty.into(),
            align: None,
        }
    }

    pub fn alloca_aligned(result: impl Into<String>, ty: impl Into<Type>, align: u32) -> Self {
        Instruction::Alloca {
            result: result.into(),
            ty: ty.into(),
            align: Some(align),
        }
    }

    pub fn load(result: impl Into<String>, ty: impl Into<Type>, ptr: impl Into<Value>) -> Self {
        Instruction::Load {
            result: result.into(),
            ty: ty.into(),
            ptr: ptr.into(),
            align: None,
        }
    }

    pub fn store(ty: impl Into<Type>, value: impl Into<Value>, ptr: impl Into<Value>) -> Self {
        Instruction::Store {
            ty: ty.into(),
            value: value.into(),
            ptr: ptr.into(),
            align: None,
        }
    }

    pub fn call(
        result: Option<String>,
        ret: RetType,
        callee: impl Into<Value>,
        args: Vec<CallArg>,
    ) -> Self {
        Instruction::Call {
            result,
            ret,
            callee: callee.into(),
            args,
        }
    }

    pub fn ret(ty: impl Into<Type>, value: Option<Value>) -> Self {
        Instruction::Ret {
            ty: ty.into(),
            value,
        }
    }

    pub fn br(target: impl Into<String>) -> Self {
        Instruction::Br {
            target: target.into(),
        }
    }

    pub fn cond_br(
        cond: impl Into<Value>,
        then_label: impl Into<String>,
        else_label: impl Into<String>,
    ) -> Self {
        Instruction::CondBr {
            cond: cond.into(),
            then_label: then_label.into(),
            else_label: else_label.into(),
        }
    }

    pub fn extract_value(
        result: impl Into<String>,
        aggregate_ty: impl Into<Type>,
        aggregate: impl Into<Value>,
        index: u32,
    ) -> Self {
        Instruction::ExtractValue {
            result: result.into(),
            aggregate_ty: aggregate_ty.into(),
            aggregate: aggregate.into(),
            indices: vec![index],
        }
    }

    pub fn insert_value(
        result: impl Into<String>,
        aggregate_ty: impl Into<Type>,
        aggregate: impl Into<Value>,
        element_ty: impl Into<Type>,
        element: impl Into<Value>,
        index: u32,
    ) -> Self {
        Instruction::InsertValue {
            result: result.into(),
            aggregate_ty: aggregate_ty.into(),
            aggregate: aggregate.into(),
            element_ty: element_ty.into(),
            element: element.into(),
            index,
        }
    }

    pub fn gep(
        result: impl Into<String>,
        base_ty: impl Into<Type>,
        base: impl Into<Value>,
        indices: Vec<(Type, Value)>,
    ) -> Self {
        Instruction::Gep {
            result: result.into(),
            base_ty: base_ty.into(),
            base: base.into(),
            indices,
        }
    }

    pub fn binary(
        result: impl Into<String>,
        op: BinaryOp,
        ty: impl Into<Type>,
        lhs: impl Into<Value>,
        rhs: impl Into<Value>,
    ) -> Self {
        Instruction::Binary {
            result: result.into(),
            op,
            ty: ty.into(),
            lhs: lhs.into(),
            rhs: rhs.into(),
        }
    }

    pub fn icmp(
        result: impl Into<String>,
        pred: CmpPred,
        ty: impl Into<Type>,
        lhs: impl Into<Value>,
        rhs: impl Into<Value>,
    ) -> Self {
        Instruction::Icmp {
            result: result.into(),
            pred,
            ty: ty.into(),
            lhs: lhs.into(),
            rhs: rhs.into(),
        }
    }

    pub fn phi(
        result: impl Into<String>,
        ty: impl Into<Type>,
        incoming: Vec<(Value, String)>,
    ) -> Self {
        Instruction::Phi {
            result: result.into(),
            ty: ty.into(),
            incoming,
        }
    }

    pub fn zext(
        result: impl Into<String>,
        from: impl Into<Type>,
        value: impl Into<Value>,
        to: impl Into<Type>,
    ) -> Self {
        Instruction::Zext {
            result: result.into(),
            from: from.into(),
            value: value.into(),
            to: to.into(),
        }
    }

    pub fn ptrtoint(result: impl Into<String>, ptr: impl Into<Value>, to: impl Into<Type>) -> Self {
        Instruction::PtrToInt {
            result: result.into(),
            ptr: ptr.into(),
            to: to.into(),
        }
    }

    pub fn inttoptr(
        result: impl Into<String>,
        value: impl Into<Value>,
        to: impl Into<Type>,
    ) -> Self {
        Instruction::IntToPtr {
            result: result.into(),
            value: value.into(),
            to: to.into(),
        }
    }

    #[allow(dead_code)]
    pub fn extract_element(
        result: impl Into<String>,
        vector_ty: impl Into<Type>,
        vector: impl Into<Value>,
        index: u32,
    ) -> Self {
        Instruction::ExtractElement {
            result: result.into(),
            vector_ty: vector_ty.into(),
            vector: vector.into(),
            index: Value::Int(i64::from(index)),
        }
    }

    #[allow(dead_code)]
    pub fn extract_element_dynamic(
        result: impl Into<String>,
        vector_ty: impl Into<Type>,
        vector: impl Into<Value>,
        index: impl Into<Value>,
    ) -> Self {
        Instruction::ExtractElement {
            result: result.into(),
            vector_ty: vector_ty.into(),
            vector: vector.into(),
            index: index.into(),
        }
    }

    #[allow(dead_code)]
    pub fn insert_element(
        result: impl Into<String>,
        vector_ty: impl Into<Type>,
        vector: impl Into<Value>,
        element_ty: impl Into<Type>,
        element: impl Into<Value>,
        index: u32,
    ) -> Self {
        Instruction::InsertElement {
            result: result.into(),
            vector_ty: vector_ty.into(),
            vector: vector.into(),
            element_ty: element_ty.into(),
            element: element.into(),
            index: Value::Int(i64::from(index)),
        }
    }

    #[allow(dead_code)]
    pub fn insert_element_dynamic(
        result: impl Into<String>,
        vector_ty: impl Into<Type>,
        vector: impl Into<Value>,
        element_ty: impl Into<Type>,
        element: impl Into<Value>,
        index: impl Into<Value>,
    ) -> Self {
        Instruction::InsertElement {
            result: result.into(),
            vector_ty: vector_ty.into(),
            vector: vector.into(),
            element_ty: element_ty.into(),
            element: element.into(),
            index: index.into(),
        }
    }

    #[allow(dead_code)]
    pub fn trunc(
        result: impl Into<String>,
        from: impl Into<Type>,
        value: impl Into<Value>,
        to: impl Into<Type>,
    ) -> Self {
        Instruction::Trunc {
            result: result.into(),
            from: from.into(),
            value: value.into(),
            to: to.into(),
        }
    }

    pub fn select(
        result: impl Into<String>,
        cond: impl Into<Value>,
        ty: impl Into<Type>,
        true_value: impl Into<Value>,
        false_value: impl Into<Value>,
    ) -> Self {
        Instruction::Select {
            result: result.into(),
            cond_ty: Type::I1,
            cond: cond.into(),
            ty: ty.into(),
            true_value: true_value.into(),
            false_value: false_value.into(),
        }
    }

    #[allow(dead_code)]
    pub fn select_typed(
        result: impl Into<String>,
        cond_ty: impl Into<Type>,
        cond: impl Into<Value>,
        ty: impl Into<Type>,
        true_value: impl Into<Value>,
        false_value: impl Into<Value>,
    ) -> Self {
        Instruction::Select {
            result: result.into(),
            cond_ty: cond_ty.into(),
            cond: cond.into(),
            ty: ty.into(),
            true_value: true_value.into(),
            false_value: false_value.into(),
        }
    }
}

impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Instruction::Alloca { result, ty, align } => {
                write!(f, "{result} = alloca {ty}")?;
                if let Some(align) = align {
                    write!(f, ", align {align}")?;
                }
            }
            Instruction::Load {
                result,
                ty,
                ptr,
                align,
            } => {
                write!(f, "{result} = load {ty}, ptr {ptr}")?;
                if let Some(align) = align {
                    write!(f, ", align {align}")?;
                }
            }
            Instruction::Store {
                ty,
                value,
                ptr,
                align,
            } => {
                write!(f, "store {ty} {value}, ptr {ptr}")?;
                if let Some(align) = align {
                    write!(f, ", align {align}")?;
                }
            }
            Instruction::Binary {
                result,
                op,
                ty,
                lhs,
                rhs,
            } => write!(f, "{result} = {op} {ty} {lhs}, {rhs}")?,
            Instruction::Icmp {
                result,
                pred,
                ty,
                lhs,
                rhs,
            } => write!(f, "{result} = icmp {pred} {ty} {lhs}, {rhs}")?,
            Instruction::Call {
                result,
                ret,
                callee,
                args,
            } => {
                if let Some(result) = result {
                    write!(f, "{result} = ")?;
                }
                write!(f, "call {ret} {callee}(")?;
                for (index, arg) in args.iter().enumerate() {
                    if index > 0 {
                        f.write_str(", ")?;
                    }
                    write!(f, "{arg}")?;
                }
                f.write_str(")")?;
            }
            Instruction::Ret { ty, value } => match value {
                Some(value) => write!(f, "ret {ty} {value}")?,
                None => f.write_str("ret void")?,
            },
            Instruction::Br { target } => write!(f, "br label %{target}")?,
            Instruction::CondBr {
                cond,
                then_label,
                else_label,
            } => write!(f, "br i1 {cond}, label %{then_label}, label %{else_label}")?,
            Instruction::Phi {
                result,
                ty,
                incoming,
            } => {
                write!(f, "{result} = phi {ty} ")?;
                for (index, (value, label)) in incoming.iter().enumerate() {
                    if index > 0 {
                        f.write_str(", ")?;
                    }
                    write!(f, "[ {value}, %{label} ]")?;
                }
            }
            Instruction::ExtractValue {
                result,
                aggregate_ty,
                aggregate,
                indices,
            } => {
                write!(f, "{result} = extractvalue {aggregate_ty} {aggregate}")?;
                for index in indices {
                    write!(f, ", {index}")?;
                }
            }
            Instruction::InsertValue {
                result,
                aggregate_ty,
                aggregate,
                element_ty,
                element,
                index,
            } => write!(
                f,
                "{result} = insertvalue {aggregate_ty} {aggregate}, {element_ty} {element}, {index}"
            )?,
            Instruction::Gep {
                result,
                base_ty,
                base,
                indices,
            } => {
                write!(f, "{result} = getelementptr {base_ty}, ptr {base}")?;
                for (ty, index) in indices {
                    write!(f, ", {ty} {index}")?;
                }
            }
            Instruction::Select {
                result,
                cond_ty,
                cond,
                ty,
                true_value,
                false_value,
            } => write!(
                f,
                "{result} = select {cond_ty} {cond}, {ty} {true_value}, {ty} {false_value}"
            )?,
            Instruction::Zext {
                result,
                from,
                value,
                to,
            } => write!(f, "{result} = zext {from} {value} to {to}")?,
            Instruction::PtrToInt { result, ptr, to } => {
                write!(f, "{result} = ptrtoint ptr {ptr} to {to}")?
            }
            Instruction::IntToPtr { result, value, to } => {
                write!(f, "{result} = inttoptr i64 {value} to {to}")?
            }
            Instruction::ExtractElement {
                result,
                vector_ty,
                vector,
                index,
            } => write!(
                f,
                "{result} = extractelement {vector_ty} {vector}, i32 {index}"
            )?,
            Instruction::InsertElement {
                result,
                vector_ty,
                vector,
                element_ty,
                element,
                index,
            } => write!(
                f,
                "{result} = insertelement {vector_ty} {vector}, {element_ty} {element}, i32 {index}"
            )?,
            Instruction::Trunc {
                result,
                from,
                value,
                to,
            } => write!(f, "{result} = trunc {from} {value} to {to}")?,
            Instruction::Unreachable => f.write_str("unreachable")?,
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    pub label: String,
    pub instructions: Vec<Instruction>,
}

impl Block {
    pub fn new(label: impl Into<String>) -> Self {
        Block {
            label: label.into(),
            instructions: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Function {
    pub linkage: Linkage,
    pub ret: RetType,
    pub name: String,
    pub params: Vec<Param>,
    pub attrs: Vec<FunctionAttr>,
    pub blocks: Vec<Block>,
}

impl Function {
    pub fn new(name: impl Into<String>, ret: RetType) -> Self {
        Function {
            linkage: Linkage::External,
            ret,
            name: name.into(),
            params: Vec::new(),
            attrs: Vec::new(),
            blocks: Vec::new(),
        }
    }
}

impl fmt::Display for Function {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "define {}{} {}(", self.linkage, self.ret, self.name)?;
        for (index, param) in self.params.iter().enumerate() {
            if index > 0 {
                f.write_str(", ")?;
            }
            write!(f, "{param}")?;
        }
        f.write_str(")")?;
        for attr in &self.attrs {
            write!(f, "{attr}")?;
        }
        writeln!(f, " {{")?;
        for block in &self.blocks {
            writeln!(f, "{}:", block.label)?;
            for instruction in &block.instructions {
                writeln!(f, "  {instruction}")?;
            }
        }
        writeln!(f, "}}")
    }
}

/// A complete textual LLVM IR module.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Module {
    pub id: String,
    pub source_filename: String,
    pub target_triple: String,
    pub types: Vec<NamedType>,
    pub runtime_declarations: Vec<Declaration>,
    pub extern_declarations: Vec<Declaration>,
    /// Cross-module octo function declarations (separate compilation, D110).
    pub octo_declarations: Vec<Declaration>,
    pub string_globals: Vec<Global>,
    pub trap_globals: Vec<Global>,
    pub used_global: Option<Global>,
    pub helpers: Vec<Function>,
    pub functions: Vec<Function>,
    pub main: Option<Function>,
}

impl Module {
    pub fn new(target_triple: impl Into<String>) -> Self {
        Module {
            id: "octo".to_string(),
            source_filename: "octo".to_string(),
            target_triple: target_triple.into(),
            types: Vec::new(),
            runtime_declarations: Vec::new(),
            extern_declarations: Vec::new(),
            octo_declarations: Vec::new(),
            string_globals: Vec::new(),
            trap_globals: Vec::new(),
            used_global: None,
            helpers: Vec::new(),
            functions: Vec::new(),
            main: None,
        }
    }

    pub fn print(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "; ModuleID = '{}'", self.id);
        let _ = writeln!(out, "source_filename = \"{}\"", self.source_filename);
        let _ = writeln!(out, "\ntarget triple = \"{}\"\n", self.target_triple);
        for ty in &self.types {
            let _ = write!(out, "{ty}");
        }
        out.push('\n');
        for declaration in &self.runtime_declarations {
            let _ = write!(out, "{declaration}");
        }
        if !self.extern_declarations.is_empty() {
            out.push('\n');
            for declaration in &self.extern_declarations {
                let _ = write!(out, "{declaration}");
            }
        }
        if !self.octo_declarations.is_empty() {
            out.push('\n');
            for declaration in &self.octo_declarations {
                let _ = write!(out, "{declaration}");
            }
        }
        if !self.string_globals.is_empty() {
            out.push('\n');
            for global in &self.string_globals {
                let _ = writeln!(out, "{global}");
            }
        }
        if !self.trap_globals.is_empty() {
            out.push('\n');
            for global in &self.trap_globals {
                let _ = writeln!(out, "{global}");
            }
        }
        if let Some(used) = &self.used_global {
            out.push('\n');
            let _ = writeln!(out, "{used}");
        }
        out.push('\n');
        for helper in &self.helpers {
            let _ = write!(out, "{helper}");
        }
        out.push('\n');
        for function in &self.functions {
            let _ = write!(out, "{function}");
        }
        if let Some(main) = &self.main {
            out.push('\n');
            let _ = write!(out, "{main}");
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn runtime_print_declaration() -> Declaration {
        Declaration::new(
            "@octo_print",
            RetType::plain(Type::Void),
            vec![Param::unnamed(Type::Ptr), Param::unnamed(Type::I64)],
        )
    }

    #[test]
    fn prints_types_values_and_constants() {
        assert_eq!(
            Type::Struct(vec![Type::I64, Type::I1]).to_string(),
            "{ i64, i1 }"
        );
        assert_eq!(Type::array(5, Type::I8).to_string(), "[5 x i8]");
        assert_eq!(Value::int(-1).to_string(), "-1");
        assert_eq!(Value::bool(true).to_string(), "true");
        assert_eq!(Value::local("%t0").to_string(), "%t0");
        assert_eq!(
            Const::string_initializer(b"a\"b\\c\n").to_string(),
            "c\"a\\22b\\5Cc\\0A\""
        );
        assert_eq!(
            Const::string_initializer(b"").to_string(),
            "zeroinitializer"
        );
    }

    #[test]
    fn prints_declarations_and_attributes() {
        let decl = Declaration::new(
            "@rs_not",
            RetType::zeroext_i1(),
            vec![Param::unnamed(Type::I1).zeroext()],
        );
        assert_eq!(decl.to_string(), "declare zeroext i1 @rs_not(i1 zeroext)\n");

        let abort = Declaration {
            attrs: vec![FunctionAttr::NoReturn],
            ..Declaration::new(
                "@octo_abort",
                RetType::plain(Type::Void),
                vec![Param::unnamed(Type::Ptr), Param::unnamed(Type::I64)],
            )
        };
        assert_eq!(
            abort.to_string(),
            "declare void @octo_abort(ptr, i64) noreturn\n"
        );

        let byval = Declaration::new(
            "@take",
            RetType::plain(Type::Void),
            vec![
                Param::sret(Type::named("%T.COptionStr")),
                Param::byval(Type::named("%T.COptionStr")),
            ],
        );
        assert_eq!(
            byval.to_string(),
            "declare void @take(ptr sret(%T.COptionStr) align 8, ptr byval(%T.COptionStr) align 8)\n"
        );
    }

    #[test]
    fn prints_vector_types_and_lane_instructions() {
        let ty = Type::vector(4, Type::I64);
        assert_eq!(ty.to_string(), "<4 x i64>");
        let mut function = Function::new("@vec", RetType::plain(ty.clone()));
        let mut entry = Block::new("entry");
        entry.instructions.push(Instruction::binary(
            "%sum",
            BinaryOp::Add,
            ty.clone(),
            "%a",
            "%b",
        ));
        entry.instructions.push(Instruction::icmp(
            "%mask",
            CmpPred::Sgt,
            ty.clone(),
            "%sum",
            "%limit",
        ));
        entry
            .instructions
            .push(Instruction::extract_element("%lane", ty.clone(), "%sum", 0));
        entry.instructions.push(Instruction::insert_element(
            "%upd",
            ty.clone(),
            "%sum",
            Type::I64,
            "%lane",
            1,
        ));
        entry
            .instructions
            .push(Instruction::ret(ty.clone(), Some(Value::local("%upd"))));
        function.blocks.push(entry);
        let expected = "define <4 x i64> @vec() {\nentry:\n  %sum = add <4 x i64> %a, %b\n  %mask = icmp sgt <4 x i64> %sum, %limit\n  %lane = extractelement <4 x i64> %sum, i32 0\n  %upd = insertelement <4 x i64> %sum, i64 %lane, i32 1\n  ret <4 x i64> %upd\n}\n";
        assert_eq!(function.to_string(), expected);
        assert_eq!(BinaryOp::Sub.to_string(), "sub");
        assert_eq!(BinaryOp::Mul.to_string(), "mul");
        assert_eq!(BinaryOp::Or.to_string(), "or");
        assert_eq!(BinaryOp::Shl.to_string(), "shl");
        assert_eq!(BinaryOp::LShr.to_string(), "lshr");
        assert_eq!(BinaryOp::AShr.to_string(), "ashr");
    }

    #[test]
    fn prints_dynamic_lanes_vector_select_and_trunc() {
        let vec_ty = Type::vector(4, Type::I64);
        assert_eq!(Type::from("<4 x i64>"), vec_ty);
        assert_eq!(Type::from("<4 x i1>"), Type::vector(4, Type::I1));
        let mask_ty = Type::vector(4, Type::I1);
        let mut function = Function::new("@sel", RetType::plain(vec_ty.clone()));
        let mut entry = Block::new("entry");
        entry
            .instructions
            .push(Instruction::extract_element_dynamic(
                "%lane",
                vec_ty.clone(),
                "%v",
                "%idx",
            ));
        entry.instructions.push(Instruction::insert_element_dynamic(
            "%upd",
            vec_ty.clone(),
            "%v",
            Type::I64,
            "%lane",
            "%idx",
        ));
        entry.instructions.push(Instruction::select_typed(
            "%picked",
            mask_ty.clone(),
            "%mask",
            vec_ty.clone(),
            "%a",
            "%b",
        ));
        entry
            .instructions
            .push(Instruction::trunc("%i32", Type::I64, "%idx", Type::I32));
        entry.instructions.push(Instruction::ret(
            vec_ty.clone(),
            Some(Value::local("%picked")),
        ));
        function.blocks.push(entry);
        let expected = "define <4 x i64> @sel() {\nentry:\n  %lane = extractelement <4 x i64> %v, i32 %idx\n  %upd = insertelement <4 x i64> %v, i64 %lane, i32 %idx\n  %picked = select <4 x i1> %mask, <4 x i64> %a, <4 x i64> %b\n  %i32 = trunc i64 %idx to i32\n  ret <4 x i64> %picked\n}\n";
        assert_eq!(function.to_string(), expected);
    }

    #[test]
    fn prints_globals() {
        let string = Global::private_constant(
            "@.str.0",
            Type::array(5, Type::I8),
            Const::CString(b"hello".to_vec()),
            Some(1),
        );
        assert_eq!(
            string.to_string(),
            "@.str.0 = private unnamed_addr constant [5 x i8] c\"hello\", align 1"
        );
        let view = Global::private_constant(
            "@.str.val.0",
            Type::named("%T.Str"),
            Const::Aggregate(vec![
                (Type::Ptr, Const::GlobalRef("@.str.0".to_string())),
                (Type::I64, Const::Int(5)),
                (Type::I1, Const::Bool(false)),
            ]),
            Some(8),
        );
        assert_eq!(
            view.to_string(),
            "@.str.val.0 = private unnamed_addr constant %T.Str { ptr @.str.0, i64 5, i1 false }, align 8"
        );
        let used = Global::appending_global(
            "@llvm.used",
            Type::array(2, Type::Ptr),
            Const::Array(vec![
                (Type::Ptr, Const::GlobalRef("@a".to_string())),
                (Type::Ptr, Const::GlobalRef("@b".to_string())),
            ]),
            "llvm.metadata",
        );
        assert_eq!(
            used.to_string(),
            "@llvm.used = appending global [2 x ptr] [ptr @a, ptr @b], section \"llvm.metadata\""
        );
    }

    #[test]
    fn prints_instructions_and_functions() {
        let mut function = Function::new("@octo_fn_main", RetType::plain(Type::Void));
        let mut entry = Block::new("entry");
        entry.instructions.push(Instruction::load(
            "%t0",
            Type::named("%T.Str"),
            "@.str.val.0",
        ));
        entry.instructions.push(Instruction::extract_value(
            "%t1",
            Type::named("%T.Str"),
            "%t0",
            0,
        ));
        entry.instructions.push(Instruction::extract_value(
            "%t2",
            Type::named("%T.Str"),
            "%t0",
            1,
        ));
        entry.instructions.push(Instruction::call(
            None,
            RetType::plain(Type::Void),
            "@octo_print",
            vec![
                CallArg::new(Type::Ptr, "%t1"),
                CallArg::new(Type::I64, "%t2"),
            ],
        ));
        entry.instructions.push(Instruction::ret(Type::Void, None));
        function.blocks.push(entry);

        let expected = "define void @octo_fn_main() {\nentry:\n  %t0 = load %T.Str, ptr @.str.val.0\n  %t1 = extractvalue %T.Str %t0, 0\n  %t2 = extractvalue %T.Str %t0, 1\n  call void @octo_print(ptr %t1, i64 %t2)\n  ret void\n}\n";
        assert_eq!(function.to_string(), expected);
    }

    #[test]
    fn prints_module_sections() {
        let mut module = Module::new("x86_64-pc-linux-gnu");
        module.types.push(NamedType::new(
            "%T.Str",
            Type::Struct(vec![Type::Ptr, Type::I64, Type::I1]),
        ));
        module
            .runtime_declarations
            .push(runtime_print_declaration());
        module.string_globals.push(Global::private_constant(
            "@.str.0",
            Type::array(0, Type::I8),
            Const::ZeroInitializer,
            Some(1),
        ));
        let mut main = Function::new("@main", RetType::plain(Type::I64));
        let mut entry = Block::new("entry");
        entry.instructions.push(Instruction::call(
            None,
            RetType::plain(Type::Void),
            "@octo_fn_main",
            vec![],
        ));
        entry
            .instructions
            .push(Instruction::ret(Type::I64, Some(Value::int(0))));
        main.blocks.push(entry);
        module.main = Some(main);
        let printed = module.print();
        assert!(printed.starts_with(
            "; ModuleID = 'octo'\nsource_filename = \"octo\"\n\ntarget triple = \"x86_64-pc-linux-gnu\"\n\n%T.Str = type { ptr, i64, i1 }\n\ndeclare void @octo_print(ptr, i64)\n\n@.str.0 = private unnamed_addr constant [0 x i8] zeroinitializer, align 1\n\n\n\ndefine i64 @main() {\n"
        ));
        assert!(printed.ends_with("entry:\n  call void @octo_fn_main()\n  ret i64 0\n}\n"));
    }
}
