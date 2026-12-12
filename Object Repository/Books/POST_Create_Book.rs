<?xml version="1.0" encoding="UTF-8"?>
<WebServiceRequestEntity>
   <description></description>
   <name>POST_Create_Book</name>
   <tag></tag>
   <elementGuidId>2ed1bd15-ba8e-405a-b6f9-e3821ff71e88</elementGuidId>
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
   <restRequestMethod>POST</restRequestMethod>
   <restUrl>${GlobalVariable.baseUrl}/api/v1/Books</restUrl>
   <serviceType>RESTful</serviceType>
   <soapBody></soapBody>
   <soapHeader></soapHeader>
   <soapRequestMethod></soapRequestMethod>
   <soapServiceFunction></soapServiceFunction>

   <variables>
      <defaultValue>201</defaultValue>
      <description></description>
      <id>4ae7e4e3-ca4b-4bb9-b5fc-d9fdd1f7954a</id>
      <masked>false</masked>
      <name>id</name>
   </variables>
   <variables>
      <defaultValue>'Belajar Katalon API'</defaultValue>
      <description></description>
      <id>d18aa498-13de-484e-9b05-55e3dd1948f3</id>
      <masked>false</masked>
      <name>title</name>
   </variables>
   <variables>
      <defaultValue>'Buku latihan API automation'</defaultValue>
      <description></description>
      <id>4b92b6f5-c9d6-43f2-ba1e-35d32f324c64</id>
      <masked>false</masked>
      <name>description</name>
   </variables>
   <variables>
      <defaultValue>250</defaultValue>
      <description></description>
      <id>05bbf08e-6afc-46ee-869d-1321f6f3812f</id>
      <masked>false</masked>
      <name>pageCount</name>
   </variables>
   <variables>
      <defaultValue>'GET, POST, PUT, DELETE'</defaultValue>
      <description></description>
      <id>8c228df5-8696-43fb-9bcd-54bd8c49d16d</id>
      <masked>false</masked>
      <name>excerpt</name>
   </variables>
   <variables>
      <defaultValue>'2026-12-10T00:00:00Z'</defaultValue>
      <description></description>
      <id>e57bc42b-0662-47c9-81e3-23a1a6019e91</id>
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
WS.verifyResponseStatusCode(response, 200)
WS.verifyElementPropertyValue(response, 'title', 'Belajar Katalon API')</verificationScript>
   <wsdlAddress></wsdlAddress>
</WebServiceRequestEntity>
