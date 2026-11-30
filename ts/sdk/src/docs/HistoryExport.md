# HistoryExport


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **string** | Export ID | [default to undefined]
**status** | [**HistoryExportStatus**](HistoryExportStatus.md) |  | [default to undefined]
**generatedAtMillis** | **number** | When the export was generated, in milliseconds since Unix epoch. Present only once the export is ready. | [optional] [default to undefined]
**rowCount** | **number** | Number of data rows in the export. Present only once the export is ready. | [optional] [default to undefined]
**sizeBytes** | **number** | Size of the zip file in bytes. Present only once the export is ready. | [optional] [default to undefined]
**url** | **string** | Presigned S3 URL to download the zip. Present only once the export is ready; valid for a short, limited time. | [optional] [default to undefined]

## Example

```typescript
import { HistoryExport } from '@bluefin/api-client';

const instance: HistoryExport = {
    id,
    status,
    generatedAtMillis,
    rowCount,
    sizeBytes,
    url,
};
```

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)
