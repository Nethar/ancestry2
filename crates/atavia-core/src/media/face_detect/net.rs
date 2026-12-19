//! Malý interpret sítě ONNX jen pro operace, které používá detektor obličejů YuNet
//! (Conv, Relu, Sigmoid, MaxPool, Resize, Add, Transpose, Reshape). Bez závislostí,
//! aby program nenarostl o celý obecný běhový systém neuronových sítí.

use std::collections::HashMap;

/// Chyba při čtení modelu nebo výpočtu.
#[derive(Debug)]
pub struct NetError(pub String);

impl std::fmt::Display for NetError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for NetError {}

fn err<T>(msg: impl Into<String>) -> Result<T, NetError> {
    Err(NetError(msg.into()))
}

/// Tenzor typu f32 s rozměry (u obrazových dat NCHW, N = 1).
#[derive(Debug, Clone)]
pub struct Tensor {
    pub dims: Vec<usize>,
    pub data: Vec<f32>,
}

impl Tensor {
    pub fn new(dims: Vec<usize>, data: Vec<f32>) -> Self {
        debug_assert_eq!(dims.iter().product::<usize>(), data.len());
        Tensor { dims, data }
    }
}

// ── Čtení protobufu ONNX (jen potřebná pole) ──

struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
}

enum Value<'a> {
    Varint(u64),
    Bytes(&'a [u8]),
    Fixed32(u32),
    Fixed64,
}

impl<'a> Reader<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Reader { buf, pos: 0 }
    }

    fn varint(&mut self) -> Result<u64, NetError> {
        let mut v = 0u64;
        for shift in (0..64).step_by(7) {
            let Some(&b) = self.buf.get(self.pos) else {
                return err("model je useknutý");
            };
            self.pos += 1;
            v |= u64::from(b & 0x7f) << shift;
            if b & 0x80 == 0 {
                return Ok(v);
            }
        }
        err("chybné číslo v modelu")
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8], NetError> {
        let end = self.pos.checked_add(n).filter(|&e| e <= self.buf.len());
        let Some(end) = end else {
            return err("model je useknutý");
        };
        let s = &self.buf[self.pos..end];
        self.pos = end;
        Ok(s)
    }

    /// Další pole: (číslo pole, hodnota), nebo `None` na konci.
    fn next(&mut self) -> Result<Option<(u64, Value<'a>)>, NetError> {
        if self.pos >= self.buf.len() {
            return Ok(None);
        }
        let key = self.varint()?;
        let value = match key & 7 {
            0 => Value::Varint(self.varint()?),
            1 => {
                self.take(8)?;
                Value::Fixed64
            }
            2 => {
                let n = self.varint()? as usize;
                Value::Bytes(self.take(n)?)
            }
            5 => {
                let b = self.take(4)?;
                Value::Fixed32(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
            }
            _ => return err("nepodporovaný typ pole v modelu"),
        };
        Ok(Some((key >> 3, value)))
    }
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

/// Čísla typu int64 (zabalená i jednotlivě).
fn push_ints(out: &mut Vec<i64>, v: Value) -> Result<(), NetError> {
    match v {
        Value::Varint(x) => out.push(x as i64),
        Value::Bytes(b) => {
            let mut r = Reader::new(b);
            while r.pos < b.len() {
                out.push(r.varint()? as i64);
            }
        }
        _ => return err("chybný seznam čísel v modelu"),
    }
    Ok(())
}

fn push_floats(out: &mut Vec<f32>, v: Value) -> Result<(), NetError> {
    match v {
        Value::Fixed32(x) => out.push(f32::from_bits(x)),
        Value::Bytes(b) => out.extend(
            b.chunks_exact(4)
                .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])),
        ),
        _ => return err("chybný seznam čísel v modelu"),
    }
    Ok(())
}

#[derive(Debug, Default, Clone)]
struct Attr {
    i: Option<i64>,
    ints: Vec<i64>,
    s: Option<String>,
}

#[derive(Debug, Clone)]
struct Node {
    op: String,
    inputs: Vec<String>,
    outputs: Vec<String>,
    attrs: HashMap<String, Attr>,
}

impl Node {
    fn ints(&self, name: &str) -> &[i64] {
        self.attrs
            .get(name)
            .map(|a| a.ints.as_slice())
            .unwrap_or(&[])
    }
    fn int(&self, name: &str, default: i64) -> i64 {
        self.attrs.get(name).and_then(|a| a.i).unwrap_or(default)
    }
    fn string(&self, name: &str) -> Option<&str> {
        self.attrs.get(name).and_then(|a| a.s.as_deref())
    }
}

/// Konstanty modelu: tenzory f32 a celočíselné (tvary pro Reshape).
#[derive(Debug, Clone)]
enum Init {
    Float(Tensor),
    Int(Vec<i64>),
}

/// Načtená síť.
#[derive(Debug, Clone)]
pub struct Net {
    nodes: Vec<Node>,
    inits: HashMap<String, Init>,
    input: String,
    outputs: Vec<String>,
}

fn parse_tensor(b: &[u8]) -> Result<(String, Init), NetError> {
    let mut r = Reader::new(b);
    let (mut dims, mut kind, mut name) = (Vec::new(), 0i64, String::new());
    let (mut raw, mut floats, mut ints) = (None, Vec::new(), Vec::new());
    while let Some((field, v)) = r.next()? {
        match (field, v) {
            (1, v) => push_ints(&mut dims, v)?,
            (2, Value::Varint(x)) => kind = x as i64,
            (4, v) => push_floats(&mut floats, v)?,
            (7, v) => push_ints(&mut ints, v)?,
            (8, Value::Bytes(s)) => name = text(s),
            (9, Value::Bytes(s)) => raw = Some(s),
            _ => {}
        }
    }
    let dims: Vec<usize> = dims.iter().map(|&d| d.max(0) as usize).collect();
    let init = match kind {
        1 => {
            if let Some(raw) = raw {
                floats.clear();
                push_floats(&mut floats, Value::Bytes(raw))?;
            }
            if floats.len() != dims.iter().product::<usize>() {
                return err(format!("tenzor {name} má chybnou velikost"));
            }
            Init::Float(Tensor::new(dims, floats))
        }
        7 => {
            if let Some(raw) = raw {
                ints = raw
                    .chunks_exact(8)
                    .map(|c| i64::from_le_bytes(c.try_into().unwrap_or([0; 8])))
                    .collect();
            }
            Init::Int(ints)
        }
        _ => return err(format!("nepodporovaný typ tenzoru {name}")),
    };
    Ok((name, init))
}

fn parse_attr(b: &[u8]) -> Result<(String, Attr), NetError> {
    let mut r = Reader::new(b);
    let (mut name, mut a) = (String::new(), Attr::default());
    while let Some((field, v)) = r.next()? {
        match (field, v) {
            (1, Value::Bytes(s)) => name = text(s),
            (3, Value::Varint(x)) => a.i = Some(x as i64),
            (4, Value::Bytes(s)) => a.s = Some(text(s)),
            (8, v) => push_ints(&mut a.ints, v)?,
            _ => {}
        }
    }
    Ok((name, a))
}

fn parse_node(b: &[u8]) -> Result<Node, NetError> {
    let mut r = Reader::new(b);
    let mut node = Node {
        op: String::new(),
        inputs: Vec::new(),
        outputs: Vec::new(),
        attrs: HashMap::new(),
    };
    while let Some((field, v)) = r.next()? {
        match (field, v) {
            (1, Value::Bytes(s)) => node.inputs.push(text(s)),
            (2, Value::Bytes(s)) => node.outputs.push(text(s)),
            (4, Value::Bytes(s)) => node.op = text(s),
            (5, Value::Bytes(s)) => {
                let (k, a) = parse_attr(s)?;
                node.attrs.insert(k, a);
            }
            _ => {}
        }
    }
    Ok(node)
}

/// Jméno vstupu nebo výstupu grafu (ValueInfoProto, pole 1).
fn value_name(b: &[u8]) -> Result<String, NetError> {
    let mut r = Reader::new(b);
    while let Some((field, v)) = r.next()? {
        if let (1, Value::Bytes(s)) = (field, v) {
            return Ok(text(s));
        }
    }
    err("vstup modelu bez jména")
}

impl Net {
    /// Načte model ve formátu ONNX.
    pub fn from_onnx(bytes: &[u8]) -> Result<Net, NetError> {
        let mut graph = None;
        let mut r = Reader::new(bytes);
        while let Some((field, v)) = r.next()? {
            if let (7, Value::Bytes(g)) = (field, v) {
                graph = Some(g);
            }
        }
        let Some(graph) = graph else {
            return err("soubor není model ONNX");
        };
        let mut net = Net {
            nodes: Vec::new(),
            inits: HashMap::new(),
            input: String::new(),
            outputs: Vec::new(),
        };
        let mut inputs = Vec::new();
        let mut r = Reader::new(graph);
        while let Some((field, v)) = r.next()? {
            match (field, v) {
                (1, Value::Bytes(b)) => net.nodes.push(parse_node(b)?),
                (5, Value::Bytes(b)) => {
                    let (name, init) = parse_tensor(b)?;
                    net.inits.insert(name, init);
                }
                (11, Value::Bytes(b)) => inputs.push(value_name(b)?),
                (12, Value::Bytes(b)) => net.outputs.push(value_name(b)?),
                _ => {}
            }
        }
        // starší modely uvádějí konstanty i mezi vstupy
        net.input = inputs
            .into_iter()
            .find(|i| !net.inits.contains_key(i))
            .ok_or_else(|| NetError("model nemá vstup".into()))?;
        for n in &net.nodes {
            if !matches!(
                n.op.as_str(),
                "Conv"
                    | "Relu"
                    | "Sigmoid"
                    | "MaxPool"
                    | "Resize"
                    | "Add"
                    | "Transpose"
                    | "Reshape"
            ) {
                return err(format!("nepodporovaná operace {}", n.op));
            }
        }
        Ok(net)
    }

    /// Spočítá síť pro vstup; vrátí výstupy grafu podle jména.
    pub fn run(&self, input: Tensor) -> Result<HashMap<String, Tensor>, NetError> {
        // kolikrát se který mezivýsledek ještě použije (aby se paměť uvolňovala průběžně)
        let mut uses: HashMap<&str, usize> = HashMap::new();
        for n in &self.nodes {
            for i in &n.inputs {
                *uses.entry(i.as_str()).or_default() += 1;
            }
        }
        let mut values: HashMap<String, Tensor> = HashMap::new();
        values.insert(self.input.clone(), input);
        for n in &self.nodes {
            let get = |i: usize| -> Result<&Tensor, NetError> {
                let name = n.inputs.get(i).map(String::as_str).unwrap_or("");
                match values.get(name) {
                    Some(t) => Ok(t),
                    None => match self.inits.get(name) {
                        Some(Init::Float(t)) => Ok(t),
                        _ => err(format!("chybí vstup {name} operace {}", n.op)),
                    },
                }
            };
            let out = match n.op.as_str() {
                "Conv" => {
                    let bias = match n.inputs.get(2) {
                        Some(_) => Some(&get(2)?.data[..]),
                        None => None,
                    };
                    conv(get(0)?, get(1)?, bias, n)?
                }
                "Relu" => map(get(0)?, |x| x.max(0.0)),
                "Sigmoid" => map(get(0)?, |x| 1.0 / (1.0 + (-x).exp())),
                "MaxPool" => max_pool(get(0)?, n)?,
                "Resize" => resize(get(0)?, n, self.scales(n)?)?,
                "Add" => add(get(0)?, get(1)?)?,
                "Transpose" => transpose(get(0)?, n.ints("perm"))?,
                "Reshape" => {
                    let shape = match n.inputs.get(1).and_then(|s| self.inits.get(s)) {
                        Some(Init::Int(s)) => s.clone(),
                        _ => return err("Reshape bez pevného tvaru"),
                    };
                    reshape(get(0)?, &shape)?
                }
                op => return err(format!("nepodporovaná operace {op}")),
            };
            for i in &n.inputs {
                if let Some(u) = uses.get_mut(i.as_str()) {
                    *u -= 1;
                    if *u == 0 && !self.outputs.contains(i) {
                        values.remove(i);
                    }
                }
            }
            if let Some(name) = n.outputs.first() {
                values.insert(name.clone(), out);
            }
        }
        let mut result = HashMap::new();
        for o in &self.outputs {
            let t = values
                .remove(o)
                .ok_or_else(|| NetError(format!("chybí výstup {o}")))?;
            result.insert(o.clone(), t);
        }
        Ok(result)
    }

    /// Měřítka operace Resize (čtvrtý údaj = šířka, třetí = výška).
    fn scales(&self, n: &Node) -> Result<(usize, usize), NetError> {
        let s = n
            .inputs
            .get(2)
            .and_then(|s| self.inits.get(s))
            .and_then(|i| match i {
                Init::Float(t) => Some(&t.data),
                Init::Int(_) => None,
            });
        match s.map(|s| s.as_slice()) {
            Some([1.0, 1.0, h, w])
                if h.fract() == 0.0 && w.fract() == 0.0 && *h >= 1.0 && *w >= 1.0 =>
            {
                Ok((*h as usize, *w as usize))
            }
            _ => err("Resize jen s celočíselným zvětšením"),
        }
    }
}

fn map(t: &Tensor, f: impl Fn(f32) -> f32) -> Tensor {
    Tensor::new(t.dims.clone(), t.data.iter().map(|&x| f(x)).collect())
}

fn chw(t: &Tensor) -> Result<(usize, usize, usize), NetError> {
    match t.dims.as_slice() {
        [1, c, h, w] => Ok((*c, *h, *w)),
        _ => err("čekal se obrazový tenzor 1×C×H×W"),
    }
}

fn conv(x: &Tensor, w: &Tensor, bias: Option<&[f32]>, n: &Node) -> Result<Tensor, NetError> {
    let (c_in, h, wd) = chw(x)?;
    let [c_out, c_per_g, kh, kw] = w.dims[..] else {
        return err("chybné váhy konvoluce");
    };
    let group = n.int("group", 1).max(1) as usize;
    let stride = n.ints("strides").first().copied().unwrap_or(1).max(1) as usize;
    let pad = n.ints("pads").first().copied().unwrap_or(0).max(0) as usize;
    if n.ints("dilations").iter().any(|&d| d != 1) || c_in != c_per_g * group || c_out % group != 0
    {
        return err("nepodporovaná konvoluce");
    }
    let oh = (h + 2 * pad - kh) / stride + 1;
    let ow = (wd + 2 * pad - kw) / stride + 1;
    let out_per_g = c_out / group;
    let mut out = vec![0f32; c_out * oh * ow];
    for (oc, plane) in out.chunks_mut(oh * ow).enumerate() {
        if let Some(b) = bias {
            plane.fill(b[oc]);
        }
        let g = oc / out_per_g;
        for icg in 0..c_per_g {
            let ic = g * c_per_g + icg;
            let src = &x.data[ic * h * wd..(ic + 1) * h * wd];
            let k = &w.data[(oc * c_per_g + icg) * kh * kw..][..kh * kw];
            if kh == 1 && kw == 1 && stride == 1 && pad == 0 {
                let kv = k[0];
                for (o, s) in plane.iter_mut().zip(src) {
                    *o += kv * s;
                }
                continue;
            }
            for ky in 0..kh {
                for kx in 0..kw {
                    let kv = k[ky * kw + kx];
                    for oy in 0..oh {
                        let iy = (oy * stride + ky) as isize - pad as isize;
                        if iy < 0 || iy >= h as isize {
                            continue;
                        }
                        let row = &src[iy as usize * wd..][..wd];
                        let orow = &mut plane[oy * ow..][..ow];
                        // rozsah ox, pro který je vstup uvnitř obrázku
                        let lo = if kx < pad {
                            (pad - kx).div_ceil(stride)
                        } else {
                            0
                        };
                        let hi = ((wd + pad - kx).div_ceil(stride)).min(ow);
                        if stride == 1 {
                            let start = lo + kx - pad;
                            for (o, s) in orow[lo..hi].iter_mut().zip(&row[start..start + hi - lo])
                            {
                                *o += kv * s;
                            }
                        } else {
                            for ox in lo..hi {
                                orow[ox] += kv * row[ox * stride + kx - pad];
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(Tensor::new(vec![1, c_out, oh, ow], out))
}

fn max_pool(x: &Tensor, n: &Node) -> Result<Tensor, NetError> {
    let (c, h, w) = chw(x)?;
    let k = n.ints("kernel_shape").first().copied().unwrap_or(2).max(1) as usize;
    let s = n
        .ints("strides")
        .first()
        .copied()
        .unwrap_or(k as i64)
        .max(1) as usize;
    if n.ints("pads").iter().any(|&p| p != 0) || n.int("ceil_mode", 0) != 0 || h < k || w < k {
        return err("nepodporovaný MaxPool");
    }
    let (oh, ow) = ((h - k) / s + 1, (w - k) / s + 1);
    let mut out = Vec::with_capacity(c * oh * ow);
    for ch in 0..c {
        let p = &x.data[ch * h * w..][..h * w];
        for oy in 0..oh {
            for ox in 0..ow {
                let mut m = f32::NEG_INFINITY;
                for ky in 0..k {
                    for kx in 0..k {
                        m = m.max(p[(oy * s + ky) * w + ox * s + kx]);
                    }
                }
                out.push(m);
            }
        }
    }
    Ok(Tensor::new(vec![1, c, oh, ow], out))
}

fn resize(x: &Tensor, n: &Node, (sy, sx): (usize, usize)) -> Result<Tensor, NetError> {
    if n.string("mode").unwrap_or("nearest") != "nearest" {
        return err("Resize jen metodou nejbližšího bodu");
    }
    let (c, h, w) = chw(x)?;
    let (oh, ow) = (h * sy, w * sx);
    let mut out = Vec::with_capacity(c * oh * ow);
    for ch in 0..c {
        let p = &x.data[ch * h * w..][..h * w];
        for oy in 0..oh {
            let row = &p[(oy / sy) * w..][..w];
            out.extend((0..ow).map(|ox| row[ox / sx]));
        }
    }
    Ok(Tensor::new(vec![1, c, oh, ow], out))
}

fn add(a: &Tensor, b: &Tensor) -> Result<Tensor, NetError> {
    if a.dims != b.dims {
        return err("Add jen pro stejné rozměry");
    }
    Ok(Tensor::new(
        a.dims.clone(),
        a.data.iter().zip(&b.data).map(|(x, y)| x + y).collect(),
    ))
}

fn transpose(x: &Tensor, perm: &[i64]) -> Result<Tensor, NetError> {
    if perm != [0, 2, 3, 1] {
        return err("Transpose jen NCHW → NHWC");
    }
    let (c, h, w) = chw(x)?;
    let mut out = vec![0f32; c * h * w];
    for ch in 0..c {
        for i in 0..h * w {
            out[i * c + ch] = x.data[ch * h * w + i];
        }
    }
    Ok(Tensor::new(vec![1, h, w, c], out))
}

fn reshape(x: &Tensor, shape: &[i64]) -> Result<Tensor, NetError> {
    let total = x.data.len();
    let known: usize = shape
        .iter()
        .filter(|&&d| d > 0)
        .map(|&d| d as usize)
        .product();
    let dims: Vec<usize> = shape
        .iter()
        .enumerate()
        .map(|(i, &d)| match d {
            -1 => total / known.max(1),
            0 => x.dims.get(i).copied().unwrap_or(1),
            d => d as usize,
        })
        .collect();
    if dims.iter().product::<usize>() != total {
        return err("Reshape nesedí na velikost");
    }
    Ok(Tensor::new(dims, x.data.clone()))
}
