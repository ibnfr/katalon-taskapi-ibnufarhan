<?xml version="1.0" encoding="UTF-8"?>
<WebServiceRequestEntity>
   <description></description>
   <name>PUT_Update_Book</name>
   <tag></tag>
   <elementGuidId>f94c84df-b9c4-443f-b289-e4fb34f28711</elementGuidId>
   <selectorMethod>BASIC</selectorMethod>
   <useRalativeImagePath>false</useRalativeImagePath>
   <followRedirects>false</followRedirects>
   <httpBody></httpBody>
   <httpBodyContent>{
  &quot;text&quot;: &quot;{\n  \&quot;id\&quot;: ${id},\n  \&quot;title\&quot;: \&quot;${title}\&quot;,\n  \&quot;description\&quot;: \&quot;${description}\&quot;,\n  \&quot;pageCount\&quot;: ${pageCount},\n  \&quot;excerpt\&quot;: \&quot;${excerpt}\&quot;,\n  \&quot;publishDate\&quot;: \&quot;${publishDate}\&quot;\n}&quot;,
  &quot;contentType&quot;: &quot;application/json&quot;,
  &quot;charset&quot;: &quot;UTF-8&quot;
}</httpBodyContent>
   <httpBodyType>text</httpBodyType>
   <httpHeaderProperties>
      <isSelected>true</isSelected>
      <matchCondition>equals</matchCondition>
      <name>Content-Type</name>
      <type>Main</type>
      <value>application/json</value>
   </httpHeaderProperties>
   <httpHeaderProperties>
      <isSelected>true</isSelected>
      <matchCondition>equals</matchCondition>
      <name>Accept</name>
      <type>Main</type>
      <value>application/json</value>
   </httpHeaderProperties>
   <migratedVersion>5.4.1</migratedVersion>
   <restRequestMethod>PUT</restRequestMethod>
   <restUrl>${GlobalVariable.baseUrl}/api/v1/Books/${id}</restUrl>
   <serviceType>RESTful</serviceType>
   <soapBody></soapBody>
   <soapHeader></soapHeader>
   <soapRequestMethod></soapRequestMethod>
   <soapServiceFunction></soapServiceFunction>

   <variables>
      <defaultValue>201</defaultValue>
      <description></description>
      <id>a1111532-3490-423e-be25-3559a42fde91</id>
      <masked>false</masked>
      <name>id</name>
   </variables>
   <variables>
      <defaultValue>'Belajar Katalon API'</defaultValue>
      <description></description>
      <id>fa07d996-2978-4eb9-a3ef-78428114c601</id>
      <masked>false</masked>
      <name>title</name>
   </variables>
   <variables>
      <defaultValue>'Buku latihan API automation'</defaultValue>
      <description></description>
      <id>5124b787-69c5-4d42-a6a6-8368c0bacc85</id>
      <masked>false</masked>
      <name>description</name>
   </variables>
   <variables>
      <defaultValue>250</defaultValue>
      <description></description>
      <id>8b4bae0b-2983-4d36-89ed-d9bc2c6241f1</id>
      <masked>false</masked>
      <name>pageCount</name>
   </variables>
   <variables>
      <defaultValue>'GET, POST, PUT, DELETE'</defaultValue>
      <description></description>
      <id>464887c7-305b-49da-8e34-4557e9bf94af</id>
      <masked>false</masked>
      <name>excerpt</name>
   </variables>
   <variables>
      <defaultValue>'2026-12-10T00:00:00Z'</defaultValue>
      <description></description>
      <id>7a1b447e-1e8e-4f4f-a0ce-6586a4a0ad92</id>
      <masked>false</masked>
      <name>publishDate</name>
   </variables>
   <verificationScript>import static org.assertj.core.api.Assertions.*

import com.kms.katalon.core.testobject.RequestObject
import com.kms.katalon.core.testobject.ResponseObject
import com.kms.katalon.core.webservice.keyword.WSBuiltInKeywords as WS
import com.kms.katalon.core.webservice.verification.WSResponseManager

import groovy.json.JsonSlurper
import internal.GlobalVariable as GlobalVariable

RequestObject request = WSResponseManager.getInstance().getCurrentRequest()

ResponseObject response = WSResponseManager.getInstance().getCurrentResponse()
WS.verifyResponseStatusCode(response, 200)</verificationScript>
   <wsdlAddress></wsdlAddress>
</WebServiceRequestEntity>
