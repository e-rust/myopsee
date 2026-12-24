//! A emenda do H.265 quando falta quadro: as diferenças seguintes passam a se apoiar na
//! última imagem decodificada, e não numa referência que nunca chegou.
//!
//! Sem o keyframe (ou depois de um buraco), o decodificador inventa a referência que
//! falta: um quadro CINZA, sobre o qual só aparece o que se mexe. O P aponta a
//! referência pela distância no número do quadro (POC), então basta renumerar os que
//! vêm depois do buraco em sequência com o último que chegou: "o anterior" volta a
//! existir, e é a última imagem boa. O que mudou durante o buraco fica com resto até o
//! próximo keyframe, que zera a conta.

use std::borrow::Cow;
use std::collections::HashMap;

use crate::h26x::{h265_sps_poc, h265_type, nals, unescape_rbsp, Bits, SpsPoc};
use crate::media::VideoCodec;

#[derive(Clone, Copy)]
struct Pps {
    dependentes: bool,
    saida: bool,
    extras: u32,
}

struct Slice {
    primeiro: bool,
    /// O POC (lsb) e onde ele está, em bits do RBSP sem o cabeçalho do NAL. `None` =
    /// continuação de slice, que não o traz.
    poc: Option<(u32, usize)>,
}

pub struct Emenda {
    ativa: bool,
    sps: Option<SpsPoc>,
    pps: HashMap<u32, Pps>,
    /// O POC do último quadro, como veio.
    ultimo: Option<u32>,
    /// Quanto se soma ao POC que vem.
    soma: u32,
    /// A distância normal entre dois quadros seguidos.
    passo: Option<u32>,
    emendas: u64,
}

impl Emenda {
    pub fn nova(codec: VideoCodec, extradata: &[u8]) -> Self {
        let mut e = Self { ativa: codec == VideoCodec::H265, sps: None, pps: HashMap::new(), ultimo: None, soma: 0, passo: None, emendas: 0 };
        if e.ativa {
            for n in nals(extradata) {
                e.parametros(n);
            }
        }
        e
    }

    /// Quantos buracos foram emendados.
    pub fn emendas(&self) -> u64 {
        self.emendas
    }

    /// O sample pronto para o decodificador: o mesmo, ou com os quadros renumerados.
    pub fn passar<'a>(&mut self, annexb: &'a [u8]) -> Cow<'a, [u8]> {
        if !self.ativa {
            return Cow::Borrowed(annexb);
        }
        let lista = nals(annexb);
        let mut trocas: Vec<(usize, Vec<u8>)> = Vec::new();
        for (i, n) in lista.iter().enumerate() {
            match h265_type(n) {
                0..=31 => {
                    if let Some(novo) = self.slice(n) {
                        trocas.push((i, novo));
                    }
                }
                33 | 34 => self.parametros(n),
                _ => {}
            }
        }
        if trocas.is_empty() {
            return Cow::Borrowed(annexb);
        }
        let mut fora = Vec::with_capacity(annexb.len() + 64);
        let mut trocas = trocas.into_iter().peekable();
        for (i, n) in lista.iter().enumerate() {
            fora.extend_from_slice(&[0, 0, 0, 1]);
            match trocas.next_if(|t| t.0 == i) {
                Some((_, novo)) => fora.extend_from_slice(&novo),
                None => fora.extend_from_slice(n),
            }
        }
        Cow::Owned(fora)
    }

    fn parametros(&mut self, nal: &[u8]) {
        match h265_type(nal) {
            33 => self.sps = h265_sps_poc(nal),
            34 => {
                let rbsp = unescape_rbsp(nal.get(2..).unwrap_or_default());
                let mut r = Bits::new(&rbsp);
                let lido = (|| {
                    let id = r.ue()?;
                    r.ue()?; // sps id
                    Some((id, Pps { dependentes: r.bit()? == 1, saida: r.bit()? == 1, extras: r.bits(3)? }))
                })();
                if let Some((id, p)) = lido {
                    self.pps.insert(id, p);
                }
            }
            _ => {}
        }
    }

    fn cabecalho(&self, nal: &[u8], sps: &SpsPoc) -> Option<Slice> {
        // O começo basta: o POC está nos primeiros bytes.
        let rbsp = unescape_rbsp(nal.get(2..nal.len().min(64))?);
        let mut r = Bits::new(&rbsp);
        let primeiro = r.bit()? == 1;
        if (16..=23).contains(&h265_type(nal)) {
            r.bit()?;
        }
        let pps = self.pps.get(&r.ue()?)?;
        if !primeiro {
            let dependente = pps.dependentes && r.bit()? == 1;
            r.skip(sps.endereco_bits as usize)?;
            if dependente {
                return Some(Slice { primeiro, poc: None });
            }
        }
        r.skip(pps.extras as usize)?;
        r.ue()?; // tipo do slice
        if pps.saida {
            r.bit()?;
        }
        if sps.planos_separados {
            r.skip(2)?;
        }
        let onde = r.pos;
        Some(Slice { primeiro, poc: Some((r.bits(sps.poc_bits)?, onde)) })
    }

    /// Acompanha o POC; `Some` = o NAL renumerado.
    fn slice(&mut self, nal: &[u8]) -> Option<Vec<u8>> {
        let tipo = h265_type(nal);
        // IDR: a conta recomeça.
        if tipo == 19 || tipo == 20 {
            self.ultimo = Some(0);
            self.soma = 0;
            return None;
        }
        let sps = self.sps.filter(|s| !s.reordena)?;
        let s = self.cabecalho(nal, &sps)?;
        let (poc, onde) = s.poc?;
        let mascara = (1u32 << sps.poc_bits) - 1;
        // BLA e CRA também se decodificam sozinhos.
        if (16..=23).contains(&tipo) {
            self.ultimo = Some(poc);
            self.soma = 0;
            return None;
        }
        if s.primeiro {
            // Antes do primeiro keyframe não há imagem em que se apoiar.
            let ultimo = self.ultimo?;
            let andou = poc.wrapping_sub(ultimo) & mascara;
            let passo = *self.passo.get_or_insert(andou.max(1));
            if andou != 0 && andou < passo {
                self.passo = Some(andou);
            } else if andou != passo {
                self.soma = ultimo.wrapping_add(self.soma).wrapping_add(passo).wrapping_sub(poc) & mascara;
                self.emendas += 1;
            }
            self.ultimo = Some(poc);
        }
        if self.soma == 0 {
            return None;
        }
        let mut rbsp = unescape_rbsp(&nal[2..]);
        escrever(&mut rbsp, onde, sps.poc_bits, poc.wrapping_add(self.soma) & mascara);
        let mut novo = Vec::with_capacity(nal.len() + 16);
        novo.extend_from_slice(&nal[..2]);
        escapar(&rbsp, &mut novo);
        Some(novo)
    }
}

fn escrever(b: &mut [u8], onde: usize, n: u32, valor: u32) {
    for i in 0..n as usize {
        let (byte, bit) = ((onde + i) / 8, 7 - (onde + i) % 8);
        let v = ((valor >> (n as usize - 1 - i)) & 1) as u8;
        b[byte] = (b[byte] & !(1 << bit)) | (v << bit);
    }
}

/// Põe de volta os bytes de prevenção de emulação.
fn escapar(rbsp: &[u8], fora: &mut Vec<u8>) {
    let mut zeros = 0;
    for &b in rbsp {
        if zeros >= 2 && b <= 3 {
            fora.push(3);
            zeros = 0;
        }
        zeros = if b == 0 { zeros + 1 } else { 0 };
        fora.push(b);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn emenda() -> Emenda {
        let mut e = Emenda::nova(VideoCodec::H265, &[]);
        e.sps = Some(SpsPoc { planos_separados: false, poc_bits: 8, reordena: false, endereco_bits: 4 });
        e.pps.insert(0, Pps { dependentes: false, saida: false, extras: 0 });
        e
    }

    fn idr() -> Vec<u8> {
        vec![0, 0, 0, 1, 19 << 1, 1, 0xAF, 0x11]
    }

    /// Um P de um slice só: primeiro=1, pps=ue(0), tipo=ue(1), POC de 8 bits.
    fn p(poc: u8) -> Vec<u8> {
        let v = (0b11_010u32 << 27) | ((poc as u32) << 19) | 0x5A5A;
        let mut d = vec![0, 0, 0, 1, 1 << 1, 1];
        escapar(&v.to_be_bytes(), &mut d);
        escapar(&[0, 0, 1, 0x80], &mut d);
        d
    }

    fn poc(e: &Emenda, d: &[u8]) -> u32 {
        e.cabecalho(nals(d)[0], &e.sps.unwrap()).unwrap().poc.unwrap().0
    }

    fn passa(e: &mut Emenda, d: &[u8]) -> u32 {
        let r = e.passar(d).into_owned();
        poc(e, &r)
    }

    #[test]
    fn sequencia_inteira_nao_muda() {
        let mut e = emenda();
        e.passar(&idr());
        for i in 1..600u32 {
            let d = p(i as u8);
            assert!(matches!(e.passar(&d), Cow::Borrowed(_)), "quadro {i}, com o POC dando a volta");
        }
        assert_eq!(e.emendas(), 0);
    }

    #[test]
    fn keyframe_perdido_continua_do_ultimo_quadro() {
        let mut e = emenda();
        e.passar(&idr());
        for i in 1..=47 {
            assert_eq!(passa(&mut e, &p(i)), i as u32);
        }
        // O IDR se perdeu: o POC recomeça sem ele.
        assert_eq!(passa(&mut e, &p(1)), 48);
        assert_eq!(passa(&mut e, &p(2)), 49);
        assert_eq!(e.emendas(), 1);
        e.passar(&idr());
        assert_eq!(passa(&mut e, &p(1)), 1, "o keyframe zera a conta");
    }

    #[test]
    fn quadros_perdidos_no_meio_tambem_emendam() {
        let mut e = emenda();
        e.passar(&idr());
        passa(&mut e, &p(1));
        assert_eq!(passa(&mut e, &p(9)), 2);
        assert_eq!(passa(&mut e, &p(12)), 3);
        assert_eq!(passa(&mut e, &p(13)), 4);
        assert_eq!(e.emendas(), 2);
    }

    #[test]
    fn so_o_poc_muda_no_sample() {
        let mut e = emenda();
        e.passar(&idr());
        passa(&mut e, &p(1));
        // Renumerado para 2, tem de sair igual ao quadro 2 de verdade.
        assert_eq!(e.passar(&p(200)).into_owned(), p(2));
    }

    #[test]
    fn sem_keyframe_ou_com_quadro_b_nao_mexe() {
        let mut e = emenda();
        assert!(matches!(e.passar(&p(9)), Cow::Borrowed(_)));
        e.sps.as_mut().unwrap().reordena = true;
        e.passar(&idr());
        assert!(matches!(e.passar(&p(9)), Cow::Borrowed(_)));
        assert!(matches!(Emenda::nova(VideoCodec::H264, &[]).passar(&[0, 0, 1, 0x41, 1]), Cow::Borrowed(_)));
    }
}
