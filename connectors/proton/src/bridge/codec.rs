//! The protobuf codec the generated gRPC code uses: prost messages over tonic's buffers.

use std::marker::PhantomData;

use prost::Message;
use tonic::Status;
use tonic::codec::{Codec, DecodeBuf, Decoder, EncodeBuf, Encoder};

/// Encodes `Out` and decodes `In`; the generated code names it with `default()`.
pub struct ProstCodec<Out, In>(PhantomData<(Out, In)>);

impl<Out, In> Default for ProstCodec<Out, In> {
    fn default() -> Self {
        ProstCodec(PhantomData)
    }
}

impl<Out, In> Codec for ProstCodec<Out, In>
where
    Out: Message + Send + 'static,
    In: Message + Default + Send + 'static,
{
    type Encode = Out;
    type Decode = In;
    type Encoder = ProstEncoder<Out>;
    type Decoder = ProstDecoder<In>;

    fn encoder(&mut self) -> Self::Encoder {
        ProstEncoder(PhantomData)
    }

    fn decoder(&mut self) -> Self::Decoder {
        ProstDecoder(PhantomData)
    }
}

pub struct ProstEncoder<Out>(PhantomData<Out>);

impl<Out: Message> Encoder for ProstEncoder<Out> {
    type Item = Out;
    type Error = Status;

    fn encode(&mut self, item: Out, buffer: &mut EncodeBuf<'_>) -> Result<(), Status> {
        item.encode(buffer)
            .map_err(|error| Status::internal(format!("encoding a message: {error}")))
    }
}

pub struct ProstDecoder<In>(PhantomData<In>);

impl<In: Message + Default> Decoder for ProstDecoder<In> {
    type Item = In;
    type Error = Status;

    fn decode(&mut self, buffer: &mut DecodeBuf<'_>) -> Result<Option<In>, Status> {
        In::decode(buffer)
            .map(Some)
            .map_err(|error| Status::internal(format!("decoding a message: {error}")))
    }
}
